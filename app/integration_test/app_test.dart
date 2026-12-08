// End-to-end on the desktop platform it runs on (decision U8): the real Rust core, a temporary
// library and a small folder created by the test. Only the file dialogs are replaced.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:pme_app/src/app.dart';
import 'package:pme_app/src/hub_api.dart';
import 'package:pme_app/src/library_api.dart';
import 'package:pme_app/src/rust/frb_generated.dart';

class ScriptedDialogs implements Dialogs {
  ScriptedDialogs(this.folders);
  final List<String> folders;

  @override
  Future<String?> pickFolder(String title) async =>
      folders.isEmpty ? null : folders.removeAt(0);

  @override
  Future<String?> pickFile(String title) async => null;
}

List<int> jpeg(int seed) => [
  0xFF,
  0xD8,
  0xFF,
  0xE0,
  ...List.generate(3000, (i) => (i * seed) & 0xFF),
];

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('import a folder and see it in the timeline and posture', (
    tester,
  ) async {
    final root = Directory.systemTemp.createTempSync('pme_app_it_');
    final src = Directory('${root.path}/photos')..createSync();
    for (var i = 1; i <= 3; i++) {
      File('${src.path}/IMG_$i.jpg').writeAsBytesSync(jpeg(i));
    }
    File('${src.path}/notes.txt').writeAsStringSync('not media');
    final before = {
      for (final f in src.listSync().whereType<File>())
        f.path: f.readAsBytesSync().toString(),
    };
    final library = '${root.path}/library';

    await tester.pumpWidget(
      PmeApp(
        api: const RustLibraryApi(),
        dialogs: ScriptedDialogs([library, src.path]),
        hub: const RustHubApi(),
      ),
    );
    await tester.tap(find.byKey(const Key('open-library')));
    await tester.pumpAndSettle();
    expect(find.text('The library is empty. Import a folder.'), findsOneWidget);
    // The worker was found next to the app and the sandbox works on this machine.
    expect(find.textContaining('Metadata cannot be read'), findsNothing);

    await tester.tap(find.text('Import'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('import-folder')));
    for (var i = 0; i < 100; i++) {
      await tester.pump(const Duration(milliseconds: 100));
      if (find.byKey(const Key('import-finished')).evaluate().isNotEmpty) break;
    }
    expect(find.byKey(const Key('import-finished')), findsOneWidget);
    expect(find.text('4 of 4 files'), findsOneWidget);
    expect(find.textContaining('Imported 3'), findsOneWidget);

    await tester.tap(find.text('Timeline'));
    await tester.pumpAndSettle();
    for (var i = 1; i <= 3; i++) {
      expect(find.text('IMG_$i.jpg'), findsOneWidget);
    }
    expect(find.textContaining('from file time'), findsNWidgets(3));

    await tester.tap(find.text('Protection'));
    await tester.pumpAndSettle();
    expect(find.text('Standard: 3 of 3 below the minimum'), findsOneWidget);
    expect(find.textContaining('intact'), findsOneWidget);

    // The sources are unchanged.
    for (final f in src.listSync().whereType<File>()) {
      expect(f.readAsBytesSync().toString(), before[f.path]);
    }
  });
}
