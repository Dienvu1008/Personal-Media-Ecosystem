// Widget tests with a fake library and fake dialogs (decision U8). No Rust is loaded.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:pme_app/src/app.dart';
import 'package:pme_app/src/hub_api.dart';
import 'package:pme_app/src/hub_view.dart';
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
  final privacy = <String, String>{};
  final protectedRevisions = <String, int>{};
  final resolved = <String>[];
  var pendingConflicts = <ConflictInfo>[];
  int syncRuns = 0;

  @override
  Stream<SyncProgressInfo> syncToHub() async* {
    syncRuns++;
    SyncProgressInfo ev(int done, {bool finished = false}) => SyncProgressInfo(
      total: 2,
      done: done,
      committed: done,
      sentBytes: done * 1000,
      conflicts: finished ? 1 : 0,
      failed: 0,
      reconciled: finished,
      receipts: finished ? 1 : 0,
      finished: finished,
      failures: const [],
    );
    yield ev(0);
    yield ev(1);
    pendingConflicts = [
      const ConflictInfo(
        assetId: 'a9',
        fileName: 'gone.jpg',
        note: 'deleted at the Hub',
      ),
    ];
    yield ev(2, finished: true);
  }

  @override
  Future<void> setPrivacy(String assetId, String p) async =>
      privacy[assetId] = p;

  @override
  Future<AssetHubState> assetHubState(String assetId) async => AssetHubState(
    privacy: privacy[assetId] ?? 'Normal',
    revisions: 2,
    atHub: 1,
    pending: 1,
    conflict: 0,
    localOnly: 0,
    protected: protectedRevisions[assetId] ?? 0,
    protectedAt: (protectedRevisions[assetId] ?? 0) > 0 ? 1800000000 : null,
    hubState: 'active',
  );

  @override
  Future<List<ConflictInfo>> conflicts() async => pendingConflicts;

  @override
  Future<void> resolveConflict(
    String assetId, {
    required bool sendAsNew,
  }) async {
    resolved.add('$assetId:$sendAsNew');
    pendingConflicts = [];
  }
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
  await tester.pumpWidget(PmeApp(api: api, dialogs: d, hub: FakeHub()));
  expect(find.text('No library is open'), findsOneWidget);
  await tester.tap(find.byKey(const Key('open-library')));
  await tester.pumpAndSettle();
}

const devFp = 'a1b2 c3d4 e5f6 0718 293a 4b5c 6d7e 8f90';
const hubFp = '0011 2233 4455 6677 8899 aabb ccdd eeff';

HubStatus hubState(String state, {String? message}) => HubStatus(
  state: state,
  hubAddress: state == 'unpaired' ? null : '192.0.2.5:7443',
  hubFingerprint: state == 'unpaired' ? null : hubFp,
  deviceFingerprint: state == 'unpaired' ? null : devFp,
  deviceId: state == 'unpaired' ? null : 'dev1',
  confirmBy: state == 'pending' ? 1800000900 : null,
  message: message,
);

class FakeHub implements HubApi {
  HubStatus current = hubState('unpaired');
  final begun = <String>[];
  int polls = 0;
  int confirmAfterPolls = 2;
  Object? failBegin;
  HubStatus? onCheck;

  @override
  Future<HubStatus> status() async => current;

  @override
  String defaultDeviceName() => 'Test PC';

  @override
  Future<HubStatus> beginPairing(
    String address,
    String code,
    String name,
  ) async {
    if (failBegin != null) throw failBegin!;
    begun.add('$address|$code|$name');
    return current = hubState('pending');
  }

  @override
  Future<HubStatus> pollPairing() async {
    polls++;
    if (polls >= confirmAfterPolls) current = hubState('paired');
    return current;
  }

  @override
  Future<void> cancelPairing() async => current = hubState('unpaired');

  @override
  Future<HubStatus> checkConnection() async =>
      current = onCheck ?? hubState('paired', message: 'Connected.');

  ProtectionStatus protection = const ProtectionStatus(state: 'ready');
  static const code =
      'abcd-efgh-ijkl-mnop-qrst-uvwx-yz23-4567-abcd-efgh-ijkl-mnop-qrst-uvwx-yz';
  final started = <bool>[];
  final typed = <String>[];
  int cancelled = 0;

  @override
  String protectionDisclosure() =>
      'The backup copies of your library will be encrypted with a key that only you hold. '
      'We cannot recover it for you and neither can anyone else.';

  @override
  Future<ProtectionStatus> protectionStatus() async => protection;

  @override
  Future<String> startProtection({required bool disclosureAccepted}) async {
    started.add(disclosureAccepted);
    if (!disclosureAccepted) throw 'read and accept the explanation first';
    return code;
  }

  @override
  Future<ProtectionStatus> confirmProtection(String t) async {
    typed.add(t);
    if (t != code) throw 'that is not the code shown';
    return protection = const ProtectionStatus(
      state: 'enabled',
      keyId: 'k1',
      message: 'Protection is on.',
    );
  }

  @override
  void cancelProtection() => cancelled++;
}

Future<FakeHub> openHub(WidgetTester tester, FakeHub hub) async {
  await tester.pumpWidget(
    PmeApp(api: FakeApi(), dialogs: FakeDialogs(), hub: hub),
  );
  await tester.tap(find.byKey(const Key('open-hub')));
  await tester.pumpAndSettle();
  return hub;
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

  testWidgets('pairing shows both fingerprints, waits, then shows paired', (
    tester,
  ) async {
    final hub = await openHub(tester, FakeHub());
    expect(find.text('Pair with a Hub'), findsWidgets);
    await tester.enterText(
      find.byKey(const Key('hub-address')),
      '192.0.2.5:7443',
    );
    await tester.enterText(find.byKey(const Key('hub-code')), 'abcd-efgh');
    await tester.tap(find.byKey(const Key('hub-pair')));
    await tester.pump();
    await tester.pump();
    expect(hub.begun, ['192.0.2.5:7443|abcd-efgh|Test PC']);
    expect(find.byKey(const Key('hub-waiting')), findsOneWidget);
    expect(find.text(devFp), findsOneWidget);
    expect(find.text(hubFp), findsOneWidget);
    expect(find.textContaining('pme_hub pair confirm dev1'), findsOneWidget);
    // Polls every 2 seconds until the Hub confirms.
    await tester.pump(const Duration(seconds: 2));
    await tester.pump();
    expect(hub.polls, 1);
    expect(find.byKey(const Key('hub-waiting')), findsOneWidget);
    await tester.pump(const Duration(seconds: 2));
    await tester.pump();
    expect(hub.polls, 2);
    expect(find.byKey(const Key('hub-paired')), findsOneWidget);
    // No more polling once paired.
    await tester.pump(const Duration(seconds: 10));
    expect(hub.polls, 2);
  });

  testWidgets('a wrong Hub or code is reported and nothing is paired', (
    tester,
  ) async {
    final hub = FakeHub()
      ..failBegin =
          'this is not the Hub you meant: its key does not match the pairing code';
    await openHub(tester, hub);
    await tester.enterText(find.byKey(const Key('hub-address')), 'x:1');
    await tester.tap(find.byKey(const Key('hub-pair')));
    await tester.pumpAndSettle();
    expect(find.textContaining('not the Hub you meant'), findsOneWidget);
    expect(find.byKey(const Key('hub-pair')), findsOneWidget);
  });

  testWidgets('a revoked device returns to the pairing form with the reason', (
    tester,
  ) async {
    final hub = FakeHub()
      ..current = hubState('paired')
      ..onCheck = hubState(
        'unpaired',
        message: 'This device was revoked at the Hub.',
      );
    await openHub(tester, hub);
    expect(find.byKey(const Key('hub-paired')), findsOneWidget);
    await tester.tap(find.byKey(const Key('hub-check')));
    await tester.pumpAndSettle();
    expect(find.textContaining('revoked at the Hub'), findsOneWidget);
    expect(find.byKey(const Key('hub-pair')), findsOneWidget);
  });

  testWidgets('the Hub tab is in the navigation of an open library', (
    tester,
  ) async {
    await openLibrary(tester, FakeApi(), FakeDialogs());
    await tester.tap(find.text('Hub'));
    await tester.pumpAndSettle();
    expect(find.byType(HubView), findsOneWidget);
  });

  testWidgets(
    'sending the library shows progress, the end and what to decide',
    (tester) async {
      final api = FakeApi();
      tester.view.physicalSize = const Size(1400, 2400);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      final hub = FakeHub()..current = hubState('paired');
      await tester.pumpWidget(
        PmeApp(api: api, dialogs: FakeDialogs(), hub: hub),
      );
      await tester.tap(find.byKey(const Key('open-library')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Hub'));
      await tester.pumpAndSettle();
      expect(
        find.textContaining('Being at the Hub does not mean protected'),
        findsOneWidget,
      );
      await tester.ensureVisible(find.byKey(const Key('hub-send')));
      await tester.tap(find.byKey(const Key('hub-send')));
      await tester.pumpAndSettle();
      expect(api.syncRuns, 1);
      expect(find.byKey(const Key('hub-send-finished')), findsOneWidget);
      expect(find.textContaining('2 of 2'), findsOneWidget);
      expect(
        find.textContaining('caught up with the Hub first'),
        findsOneWidget,
      );
      expect(find.text('gone.jpg'), findsOneWidget);
      await tester.ensureVisible(find.byKey(const Key('conflict-new-a9')));
      await tester.tap(find.byKey(const Key('conflict-new-a9')));
      await tester.pumpAndSettle();
      expect(api.resolved, ['a9:true']);
      expect(find.text('gone.jpg'), findsNothing);
    },
  );

  testWidgets('the asset screen shows its Hub state and sets Hidden or Vault', (
    tester,
  ) async {
    final api = FakeApi();
    await openLibrary(tester, api, FakeDialogs());
    await tester.tap(find.text('file 1.jpg'));
    await tester.pumpAndSettle();
    expect(
      find.text(
        'At the Hub: 1 of 2 revisions, 1 waiting. Not yet protected by a backup.',
      ),
      findsOneWidget,
    );
    await tester.tap(find.text('Vault'));
    await tester.pumpAndSettle();
    expect(api.privacy['a1'], 'Vault');
    expect(find.textContaining('stays on this device'), findsWidgets);
    expect(find.text('Stays on this device (Vault).'), findsOneWidget);
  });

  testWidgets(
    'protect my library: the disclosure, the code once, re-entry, then on',
    (tester) async {
      tester.view.physicalSize = const Size(1400, 2400);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      final hub = FakeHub()..current = hubState('paired');
      await openHub(tester, hub);
      await tester.tap(find.byKey(const Key('protect-start')));
      await tester.pumpAndSettle();
      expect(find.textContaining('neither can anyone else'), findsOneWidget);
      final show = find.byKey(const Key('protect-show-code'));
      expect(tester.widget<FilledButton>(show).onPressed, isNull);
      expect(
        hub.started,
        isEmpty,
        reason: 'no code before the disclosure is accepted',
      );
      await tester.tap(find.byKey(const Key('protect-accept')));
      await tester.pumpAndSettle();
      await tester.tap(show);
      await tester.pumpAndSettle();
      expect(hub.started, [true]);
      expect(find.text(FakeHub.code), findsOneWidget);
      expect(find.textContaining('shown only this once'), findsOneWidget);
      await tester.tap(find.byKey(const Key('protect-wrote-it')));
      await tester.pumpAndSettle();
      expect(
        find.text(FakeHub.code),
        findsNothing,
        reason: 'the code leaves the screen',
      );
      await tester.enterText(find.byKey(const Key('protect-retype')), 'abcd');
      await tester.tap(find.byKey(const Key('protect-confirm')));
      await tester.pumpAndSettle();
      expect(find.text('that is not the code shown'), findsOneWidget);
      expect(find.byKey(const Key('protect-enabled')), findsNothing);
      await tester.enterText(
        find.byKey(const Key('protect-retype')),
        FakeHub.code,
      );
      await tester.tap(find.byKey(const Key('protect-confirm')));
      await tester.pumpAndSettle();
      expect(hub.typed, ['abcd', FakeHub.code]);
      expect(find.byKey(const Key('protect-enabled')), findsOneWidget);
      expect(find.byKey(const Key('protect-error')), findsNothing);
    },
  );

  testWidgets('cancelling the flow forgets the code', (tester) async {
    tester.view.physicalSize = const Size(1400, 2400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final hub = FakeHub()..current = hubState('paired');
    await openHub(tester, hub);
    await tester.tap(find.byKey(const Key('protect-start')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('protect-accept')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('protect-show-code')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('protect-cancel')));
    await tester.pumpAndSettle();
    expect(hub.cancelled, 1);
    expect(find.text(FakeHub.code), findsNothing);
    expect(find.byKey(const Key('protect-start')), findsOneWidget);
  });

  testWidgets('without a backup target the screen says what to do at the Hub', (
    tester,
  ) async {
    final hub = FakeHub()
      ..current = hubState('paired')
      ..protection = const ProtectionStatus(
        state: 'no-target',
        message: 'The Hub has no backup target yet. On the Hub, run "pme_hub backup configure".',
      );
    await openHub(tester, hub);
    expect(find.textContaining('pme_hub backup configure'), findsOneWidget);
    expect(find.textContaining('accepts no new items'), findsOneWidget);
    expect(find.byKey(const Key('protect-start')), findsNothing);
  });

  testWidgets('an asset is Protected only with a receipt for every revision', (
    tester,
  ) async {
    final api = FakeApi()..protectedRevisions['a1'] = 1;
    await openLibrary(tester, api, FakeDialogs());
    await tester.tap(find.text('file 1.jpg'));
    await tester.pumpAndSettle();
    expect(
      find.textContaining(
        'Protected (Standard): 1 of 2 revisions, verified on 20',
      ),
      findsOneWidget,
    );
    api.protectedRevisions['a1'] = 2;
    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.tap(find.text('file 1.jpg'));
    await tester.pumpAndSettle();
    expect(
      find.textContaining(
        'Protected (Standard): Hub copy and interim backup copy, verified on 20',
      ),
      findsOneWidget,
    );
  });
}
