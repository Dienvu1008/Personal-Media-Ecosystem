// The seam between the Hub screen and the Rust Device link (increment 02.1). Widget tests use a
// fake.
import 'rust/api/hub.dart' as rust;
import 'rust/hub.dart';

export 'rust/hub.dart';

abstract class HubApi {
  Future<HubStatus> status();
  String defaultDeviceName();
  Future<HubStatus> beginPairing(String address, String code, String name);
  Future<HubStatus> pollPairing();
  Future<void> cancelPairing();
  Future<HubStatus> checkConnection();
}

class RustHubApi implements HubApi {
  const RustHubApi();

  @override
  Future<HubStatus> status() => rust.hubStatus();

  @override
  String defaultDeviceName() => rust.defaultDeviceName();

  @override
  Future<HubStatus> beginPairing(String address, String code, String name) =>
      rust.beginPairing(address: address, code: code, name: name);

  @override
  Future<HubStatus> pollPairing() => rust.pollPairing();

  @override
  Future<void> cancelPairing() => rust.cancelPairing();

  @override
  Future<HubStatus> checkConnection() => rust.checkHubConnection();
}
