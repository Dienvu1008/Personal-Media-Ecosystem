import 'dart:async';
import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:pme_frb_app/src/rust/api/simple.dart';
import 'package:pme_frb_app/src/rust/frb_generated.dart';

// RK-T01 remainder, Windows desktop only. Mobile (Android scoped storage, iOS PhotoKit) is NOT tested.
void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('R1 long Rust work does not block the Dart event loop', (tester) async {
    await tester.runAsync(() async {
      final d = Directory.systemTemp.createTempSync('pme_r1_');
      final big = File('${d.path}/big.bin');
      final raf = big.openSync(mode: FileMode.write);
      final chunk = List<int>.filled(1 << 20, 3);
      for (var i = 0; i < 300; i++) {
        raf.writeFromSync(chunk);
      }
      raf.closeSync();

      Future<int> maxGapMs(Future<void> Function() work) async {
        final sw = Stopwatch()..start();
        var last = 0, worst = 0;
        final t = Timer.periodic(const Duration(milliseconds: 10), (_) {
          final now = sw.elapsedMilliseconds;
          if (now - last > worst) worst = now - last;
          last = now;
        });
        await work();
        t.cancel();
        return worst;
      }

      final idle = await maxGapMs(() => Future.delayed(const Duration(seconds: 1)));
      late String h;
      final sw = Stopwatch()..start();
      final busy = await maxGapMs(() async => h = await hashFile(path: big.path));
      sw.stop();
      // ignore: avoid_print
      print('RK-T01 R1 idle max timer gap ${idle} ms; during 300 MB Rust hash (${sw.elapsedMilliseconds} ms, debug build) max gap ${busy} ms');
      expect(h.length, 64);
      expect(busy, lessThan(100), reason: 'UI isolate must stay responsive while Rust works');
      d.deleteSync(recursive: true);
    });
  });

  testWidgets('R2 Rust can read files in the Windows Pictures folder without any permission prompt', (tester) async {
    await tester.runAsync(() async {
      final pics = Directory('${Platform.environment['USERPROFILE']}\\Pictures');
      final files = pics.existsSync()
          ? pics.listSync(recursive: true, followLinks: false).whereType<File>().take(5).toList()
          : <File>[];
      // ignore: avoid_print
      print('RK-T01 R2 Pictures files sampled: ${files.length}');
      if (files.isEmpty) {
        // ignore: avoid_print
        print('RK-T01 R2 INCONCLUSIVE: no files in Pictures');
        return;
      }
      final before = {for (final f in files) f.path: f.statSync().modified};
      for (final f in files) {
        expect((await hashFile(path: f.path)).length, 64);
      }
      for (final f in files) {
        expect(f.statSync().modified, before[f.path], reason: 'read-only access must not change mtime');
      }
    });
  });
}
