// Widget tests with a fake library and fake dialogs (decision U8). No Rust is loaded.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:pme_app/src/app.dart';
import 'package:pme_app/src/library_api.dart';

TimelineItem item(int i, {int revisions = 1}) => TimelineItem(
  assetId: 'a$i',
  kind: i.isEven ? 'photo' : 'video',
  fileName: 'file $i.jpg',
  size: 2048,
  revisions: revisions,
  capturedAt: '2021-01-0${i % 9 + 1}T00:00:00Z',
  capturedLabel: 'from file time',
  durationMs: i.isEven ? null : 4000,
  width: null,
  height: null,
  metadata: 'file-time-only',
);

ImportProgress progress(
  int done,
  int total, {
  bool finished = false,
}) => ImportProgress(
  total: total,
  done: done,
  imported: done,
  alreadyImported: 0,
  skippedNotMedia: 0,
  failed: finished ? 1 : 0,
  unparseable: 0,
  unsupported: 0,
  finished: finished,
  failures: finished
      ? [const FailedFile(fileName: 'locked.jpg', reason: 'could not store')]
      : const [],
);

class FakeApi implements LibraryApi {
  final opened = <String>[];
  final added = <String>[];
  int pages = 0;
  bool failOpen = false;

  @override
  Future<LibraryInfo> open(String dir) async {
    if (failOpen) throw 'not a library';
    opened.add(dir);
    return LibraryInfo(path: dir, sandboxProblem: null);
  }

  @override
  Stream<ImportProgress> importFolder(String folder) async* {
    yield progress(0, 2);
    yield progress(1, 2);
    yield progress(2, 2, finished: true);
  }

  @override
  Future<TimelinePage> timeline({String? cursor, int limit = 100}) async {
    pages++;
    return cursor == null
        ? TimelinePage(items: [item(1), item(2, revisions: 3)], next: 'c1')
        : TimelinePage(items: [item(3)], next: null);
  }

  @override
  Future<List<RevisionInfo>> revisions(String assetId) async => [
    RevisionInfo(
      revisionNumber: 1,
      isOriginal: true,
      provenance: 'unknown',
      fileName: 'file.jpg',
      size: 100,
      contentHash: 'a' * 64,
    ),
    for (final f in added)
      RevisionInfo(
        revisionNumber: 2,
        isOriginal: false,
        provenance: 'edited-or-exported-source',
        fileName: f,
        size: 120,
        contentHash: 'b' * 64,
      ),
  ];

  @override
  Future<int> addRevision(String assetId, String file) async {
    added.add(file);
    return 2;
  }

  @override
  Future<PostureInfo> posture() async => PostureInfo(
    statements: const [
      'Each Original is stored once, on this Device.',
      'No backup exists. If this disk fails, the library is lost.',
    ],
    timelineAssets: 3,
    otherFiles: 0,
    notShown: 0,
    storedObjects: 3,
    storedBytes: 6144,
    metadata: const [],
    tiers: const [
      TierInfo(
        tier: 'Standard',
        assets: 3,
        meetingMinimum: 0,
        belowMinimum: 3,
        reasons: ['no independent backup copy'],
      ),
    ],
    withoutVerifiedCopy: 0,
    newestVerification: '2026-12-07T00:00:00Z',
    lastReconcile: null,
    auditEvents: 7,
    auditChainOk: true,
  );
}

class FakeDialogs implements Dialogs {
  String? folder = '/library';
  String? file = '/edits/edited.jpg';

  @override
  Future<String?> pickFolder(String title) async => folder;

  @override
  Future<String?> pickFile(String title) async => file;
}

Future<void> openLibrary(
  WidgetTester tester,
  FakeApi api,
  FakeDialogs d,
) async {
  await tester.pumpWidget(PmeApp(api: api, dialogs: d));
  expect(find.text('No library is open'), findsOneWidget);
  await tester.tap(find.byKey(const Key('open-library')));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('opening a library shows the timeline with labels and paging', (
    tester,
  ) async {
    final api = FakeApi();
    await openLibrary(tester, api, FakeDialogs());
    expect(api.opened, ['/library']);
    expect(find.text('file 1.jpg'), findsOneWidget);
    expect(find.textContaining('from file time'), findsWidgets);
    expect(find.textContaining('3 revisions'), findsOneWidget);
    expect(find.text('file 3.jpg'), findsNothing);
    await tester.tap(find.byKey(const Key('load-more')));
    await tester.pumpAndSettle();
    expect(find.text('file 3.jpg'), findsOneWidget);
    expect(find.byKey(const Key('load-more')), findsNothing);
  });

  testWidgets('a cancelled dialog opens nothing; an error is shown', (
    tester,
  ) async {
    final api = FakeApi();
    final d = FakeDialogs()..folder = null;
    await openLibrary(tester, api, d);
    expect(api.opened, isEmpty);
    expect(find.text('No library is open'), findsOneWidget);
    api.failOpen = true;
    d.folder = '/x';
    await tester.tap(find.byKey(const Key('open-library')));
    await tester.pumpAndSettle();
    expect(find.text('not a library'), findsOneWidget);
  });

  testWidgets('import shows progress, the end and the failures', (
    tester,
  ) async {
    final api = FakeApi();
    await openLibrary(tester, api, FakeDialogs());
    await tester.tap(find.text('Import'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('import-folder')));
    await tester.pumpAndSettle();
    expect(find.text('2 of 2 files'), findsOneWidget);
    expect(find.byKey(const Key('import-finished')), findsOneWidget);
    expect(find.text('locked.jpg: could not store'), findsOneWidget);
    // The timeline reloads after an import.
    final before = api.pages;
    await tester.tap(find.text('Timeline'));
    await tester.pumpAndSettle();
    expect(api.pages, greaterThan(before));
  });

  testWidgets('an asset lists its revisions and a revision can be added', (
    tester,
  ) async {
    final api = FakeApi();
    await openLibrary(tester, api, FakeDialogs());
    await tester.tap(find.text('file 1.jpg'));
    await tester.pumpAndSettle();
    expect(find.text('file.jpg (Original)'), findsOneWidget);
    await tester.tap(find.byKey(const Key('add-revision')));
    await tester.pumpAndSettle();
    expect(api.added, ['/edits/edited.jpg']);
    expect(find.textContaining('Added as revision 2'), findsOneWidget);
    expect(find.text('/edits/edited.jpg'), findsOneWidget);
  });

  testWidgets('the protection view states the gaps and never says protected', (
    tester,
  ) async {
    final api = FakeApi();
    await openLibrary(tester, api, FakeDialogs());
    await tester.tap(find.text('Protection'));
    await tester.pumpAndSettle();
    expect(find.textContaining('No backup exists'), findsOneWidget);
    expect(find.text('Standard: 3 of 3 below the minimum'), findsOneWidget);
    expect(find.text('Audit log: 7 events, intact'), findsOneWidget);
    expect(
      find.textContaining(
        RegExp('(?<!not )protected\\.', caseSensitive: false),
      ),
      findsNothing,
    );
  });

  test('formatBytes', () {
    expect(formatBytes(512), '512 B');
    expect(formatBytes(2048), '2.0 KB');
    expect(formatBytes(5 * 1024 * 1024), '5.0 MB');
  });
}
