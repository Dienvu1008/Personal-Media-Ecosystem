// "Pair with a Hub" (increment 02.1, proposal N9; device-identity.md section 4.1, steps 2 to 10).
import 'dart:async';

import 'package:flutter/material.dart';

import 'hub_api.dart';

class HubView extends StatefulWidget {
  const HubView({
    super.key,
    required this.hub,
    this.pollEvery = const Duration(seconds: 2),
  });

  final HubApi hub;
  final Duration pollEvery;

  @override
  State<HubView> createState() => _HubViewState();
}

class _HubViewState extends State<HubView> {
  final _address = TextEditingController();
  final _code = TextEditingController();
  late final TextEditingController _name;
  HubStatus? _status;
  String? _error;
  String? _note;
  bool _busy = false;
  Timer? _poll;

  @override
  void initState() {
    super.initState();
    _name = TextEditingController(text: widget.hub.defaultDeviceName());
    _refresh();
  }

  @override
  void dispose() {
    _poll?.cancel();
    _address.dispose();
    _code.dispose();
    _name.dispose();
    super.dispose();
  }

  void _show(HubStatus s) {
    setState(() {
      _status = s;
      if (s.message != null) _note = s.message;
    });
    _poll?.cancel();
    if (s.state == 'pending') {
      _poll = Timer.periodic(widget.pollEvery, (_) => _pollOnce());
    }
  }

  Future<void> _run(Future<HubStatus> Function() op) async {
    setState(() {
      _busy = true;
      _error = null;
      _note = null;
    });
    try {
      _show(await op());
    } catch (e) {
      setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _refresh() => _run(widget.hub.status);

  Future<void> _pollOnce() async {
    try {
      final s = await widget.hub.pollPairing();
      if (mounted) _show(s);
    } catch (e) {
      // A Hub that is briefly unreachable is retried at the next tick.
      if (mounted) setState(() => _error = '$e');
    }
  }

  Future<void> _pair() => _run(
    () => widget.hub.beginPairing(_address.text, _code.text, _name.text),
  );

  Future<void> _cancel() async {
    await widget.hub.cancelPairing();
    await _refresh();
  }

  Future<void> _check() => _run(widget.hub.checkConnection);

  String _time(int unixSeconds) {
    final t = DateTime.fromMillisecondsSinceEpoch(unixSeconds * 1000).toLocal();
    String two(int v) => v.toString().padLeft(2, '0');
    return '${two(t.hour)}:${two(t.minute)}';
  }

  Widget _fingerprint(String label, String? value, Key key) {
    return ListTile(
      title: Text(label),
      subtitle: SelectableText(
        value ?? '',
        key: key,
        style: const TextStyle(
          fontFamily: 'monospace',
          fontSize: 20,
          letterSpacing: 1.2,
        ),
      ),
    );
  }

  List<Widget> _unpaired(BuildContext context) => [
    Text('Pair with a Hub', style: Theme.of(context).textTheme.titleLarge),
    const SizedBox(height: 8),
    const Text(
      'On the Hub, run "pme_hub pair start". It prints a one-time pairing code that is valid '
      'for 15 minutes. The code also tells this device which Hub key to trust, so another '
      'computer at the same address is refused.',
    ),
    const SizedBox(height: 16),
    TextField(
      key: const Key('hub-address'),
      controller: _address,
      decoration: const InputDecoration(
        labelText: 'Hub address (host:port)',
        hintText: '192.168.1.20:7443',
      ),
    ),
    TextField(
      key: const Key('hub-code'),
      controller: _code,
      minLines: 2,
      maxLines: 3,
      decoration: const InputDecoration(labelText: 'Pairing code'),
    ),
    TextField(
      key: const Key('hub-device-name'),
      controller: _name,
      decoration: const InputDecoration(
        labelText: 'Name of this device, shown at the Hub',
      ),
    ),
    const SizedBox(height: 16),
    Align(
      alignment: Alignment.centerLeft,
      child: FilledButton.icon(
        key: const Key('hub-pair'),
        onPressed: _busy ? null : _pair,
        icon: const Icon(Icons.link),
        label: const Text('Pair'),
      ),
    ),
  ];

  List<Widget> _pending(BuildContext context, HubStatus s) => [
    Text(
      'Compare the fingerprints',
      style: Theme.of(context).textTheme.titleLarge,
    ),
    const SizedBox(height: 8),
    Text(
      'On the Hub, run "pme_hub pair list". Confirm with '
      '"pme_hub pair confirm ${s.deviceId}" only if the Hub shows exactly this device '
      'fingerprint. If it shows another one, reject the pairing.',
    ),
    _fingerprint(
      'This device',
      s.deviceFingerprint,
      const Key('hub-device-fingerprint'),
    ),
    _fingerprint('Hub', s.hubFingerprint, const Key('hub-hub-fingerprint')),
    ListTile(
      leading: const SizedBox(
        width: 24,
        height: 24,
        child: CircularProgressIndicator(strokeWidth: 2),
      ),
      title: Text(
        'Waiting for confirmation at the Hub'
        '${s.confirmBy == null ? '' : ', until ${_time(s.confirmBy!)}'}',
        key: const Key('hub-waiting'),
      ),
    ),
    Align(
      alignment: Alignment.centerLeft,
      child: OutlinedButton(
        key: const Key('hub-cancel'),
        onPressed: _cancel,
        child: const Text('Cancel pairing'),
      ),
    ),
  ];

  List<Widget> _paired(BuildContext context, HubStatus s) => [
    Text(
      'Paired with the Hub at ${s.hubAddress}',
      key: const Key('hub-paired'),
      style: Theme.of(context).textTheme.titleLarge,
    ),
    _fingerprint('Hub', s.hubFingerprint, const Key('hub-hub-fingerprint')),
    _fingerprint(
      'This device',
      s.deviceFingerprint,
      const Key('hub-device-fingerprint'),
    ),
    const Text(
      'Sync arrives in a later version. Pairing alone does not protect any photo or video.',
    ),
    const SizedBox(height: 16),
    Align(
      alignment: Alignment.centerLeft,
      child: FilledButton.icon(
        key: const Key('hub-check'),
        onPressed: _busy ? null : _check,
        icon: const Icon(Icons.wifi_tethering),
        label: const Text('Check the connection'),
      ),
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final s = _status;
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        if (s == null)
          const Center(child: CircularProgressIndicator())
        else if (s.state == 'pending')
          ..._pending(context, s)
        else if (s.state == 'paired')
          ..._paired(context, s)
        else
          ..._unpaired(context),
        if (_note != null) ...[
          const SizedBox(height: 16),
          Text(_note!, key: const Key('hub-note')),
        ],
        if (_error != null) ...[
          const SizedBox(height: 16),
          Text(
            _error!,
            key: const Key('hub-error'),
            style: const TextStyle(color: Colors.red),
          ),
        ],
      ],
    );
  }
}
