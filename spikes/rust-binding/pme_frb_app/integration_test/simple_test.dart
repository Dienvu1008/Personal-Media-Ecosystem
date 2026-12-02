import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:pme_frb_app/src/rust/api/simple.dart';
import 'package:pme_frb_app/src/rust/frb_generated.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('B1 hash matches the known SHA-256 vector', (tester) async {
    final d = Directory.systemTemp.createTempSync('pme_b1_');
    final f = File('${d.path}/abc.bin')..writeAsBytesSync([0x61, 0x62, 0x63]);
    final h = await hashFile(path: f.path);
    expect(h, 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
  });

  testWidgets('B2 import: equal bytes give one object and two assets; sources untouched', (tester) async {
    final d = Directory.systemTemp.createTempSync('pme_b2_');
    final src = Directory('${d.path}/src')..createSync();
    File('${src.path}/a.jpg').writeAsStringSync('same-bytes');
    File('${src.path}/b.jpg').writeAsStringSync('same-bytes');
    File('${src.path}/tên-ảnh.jpg').writeAsStringSync('other');
    final before = {for (final f in src.listSync().whereType<File>()) f.path: f.statSync().modified};
    final r = await importSpike(src: src.path, store: '${d.path}/store', catalog: '${d.path}/catalog.db');
    expect(r.files, 3);
    expect(r.objectsCreated, 2);
    expect(r.objectsAlreadyPresent, 1);
    expect(r.assets, 3);
    expect(r.schemaVersion, '1.0');
    for (final f in src.listSync().whereType<File>()) {
      expect(f.statSync().modified, before[f.path]);
    }
  });

  testWidgets('B3 errors cross the binding as Dart exceptions', (tester) async {
    expect(() async => await hashFile(path: 'Z:/does/not/exist.bin'), throwsA(anything));
  });

  testWidgets('B4 call latency and 100 MB hash throughput', (tester) async {
    final sw = Stopwatch()..start();
    var x = 0;
    for (var i = 0; i < 100000; i++) {
      x = ping(n: x);
    }
    sw.stop();
    // ignore: avoid_print
    print('SPIKE sync call latency: ${sw.elapsedMicroseconds / 100000} us/call (100000 calls)');
    expect(x, 100000);

    final sw2 = Stopwatch()..start();
    for (var i = 0; i < 2000; i++) {
      try {
        await hashFile(path: 'Z:/none'); // async round trip, error path
      } catch (_) {}
    }
    sw2.stop();
    // ignore: avoid_print
    print('SPIKE async call (error path) latency: ${sw2.elapsedMicroseconds / 2000} us/call (2000 calls)');

    final d = Directory.systemTemp.createTempSync('pme_b4_');
    final big = File('${d.path}/big.bin');
    final raf = big.openSync(mode: FileMode.write);
    final chunk = List<int>.filled(1 << 20, 7);
    for (var i = 0; i < 100; i++) {
      raf.writeFromSync(chunk);
    }
    raf.closeSync();
    final sw3 = Stopwatch()..start();
    final h = await hashFile(path: big.path);
    sw3.stop();
    // ignore: avoid_print
    print('SPIKE hash 100 MB: ${sw3.elapsedMilliseconds} ms -> ${(100 / (sw3.elapsedMilliseconds / 1000)).toStringAsFixed(0)} MB/s sha256=$h');
    expect(h.length, 64);
  });
}