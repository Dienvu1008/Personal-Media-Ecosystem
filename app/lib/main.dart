import 'package:flutter/material.dart';

import 'src/app.dart';
import 'src/hub_api.dart';
import 'src/library_api.dart';
import 'src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(
    const PmeApp(
      api: RustLibraryApi(),
      dialogs: SystemDialogs(),
      hub: RustHubApi(),
    ),
  );
}
