// The seam between the Hub screen and the Rust Device link (increments 02.1 and 02.3). Widget
// tests use a fake.
import 'rust/api/hub.dart' as rust;
import 'rust/hub.dart';
import 'rust/protect.dart';

export 'rust/hub.dart';
export 'rust/protect.dart';

abstract class HubApi {
  Future<HubStatus> status();
  String defaultDeviceName();
  Future<HubStatus> beginPairing(String address, String code, String name);
  Future<HubStatus> pollPairing();
  Future<void> cancelPairing();
  Future<HubStatus> checkConnection();

  /// "Protect my library" (02.3): the loss disclosure, the state at the Hub, the Recovery_Code
  /// shown once after the disclosure is accepted, and its confirmation.
  String protectionDisclosure();
  Future<ProtectionStatus> protectionStatus();
  Future<String> startProtection({required bool disclosureAccepted});
  Future<ProtectionStatus> confirmProtection(String typed);
  void cancelProtection();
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

  @override
  String protectionDisclosure() => rust.protectionDisclosure();

  @override
  Future<ProtectionStatus> protectionStatus() => rust.protectionStatus();

  @override
  Future<String> startProtection({required bool disclosureAccepted}) =>
      rust.startProtection(disclosureAccepted: disclosureAccepted);

  @override
  Future<ProtectionStatus> confirmProtection(String typed) =>
      rust.confirmProtection(typed: typed);

  @override
  void cancelProtection() => rust.cancelProtection();
}
