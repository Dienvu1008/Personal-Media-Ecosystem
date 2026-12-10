// "Pair with a Hub" (increment 02.1, proposal N9; device-identity.md section 4.1, steps 2 to 10).
import 'dart:async';

import 'package:flutter/material.dart';

import 'hub_api.dart';
import 'library_api.dart';

class HubView extends StatefulWidget {
  const HubView({
    super.key,
    required this.hub,
    this.library,
    this.pollEvery = const Duration(seconds: 2),
  });

  final HubApi hub;

  /// The open library, when there is one: it can be sent to the Hub (02.2).
  final LibraryApi? library;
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
  SyncProgressInfo? _sync;
  bool _syncing = false;
  List<ConflictInfo> _conflicts = const [];

  // "Protect my library" (02.3). `_step` is idle, disclosure, code or retype. The code is kept
  // only while it is on screen and is dropped when the user moves on to typing it.
  ProtectionStatus? _protection;
  String? _protectionError;
  String _step = 'idle';
  bool _accepted = false;
  String? _shownCode;
  final _retype = TextEditingController();

  @override
  void initState() {
    super.initState();
    _name = TextEditingController(text: widget.hub.defaultDeviceName());
    _refresh();
    _loadConflicts();
  }

  @override
  void dispose() {
    _poll?.cancel();
    _address.dispose();
    _code.dispose();
    _name.dispose();
    _retype.dispose();
    if (_step != 'idle') widget.hub.cancelProtection();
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
    if (s.state == 'paired' && _step == 'idle') _loadProtection();
  }

  Future<void> _loadProtection() async {
    try {
      final p = await widget.hub.protectionStatus();
      if (mounted) {
        setState(() {
          _protection = p;
          _protectionError = null;
        });
      }
    } catch (e) {
      if (mounted) setState(() => _protectionError = '$e');
    }
  }

  void _resetProtection() {
    widget.hub.cancelProtection();
    setState(() {
      _step = 'idle';
      _accepted = false;
      _shownCode = null;
      _retype.clear();
      _protectionError = null;
    });
  }

  Future<void> _showCode() async {
    try {
      final code = await widget.hub.startProtection(
        disclosureAccepted: _accepted,
      );
      setState(() {
        _shownCode = code;
        _step = 'code';
        _protectionError = null;
      });
    } catch (e) {
      setState(() => _protectionError = '$e');
    }
  }

  Future<void> _confirmCode() async {
    setState(() => _protectionError = null);
    try {
      final p = await widget.hub.confirmProtection(_retype.text);
      setState(() {
        _protection = p;
        _step = 'idle';
        _accepted = false;
        _retype.clear();
      });
    } catch (e) {
      setState(() => _protectionError = '$e');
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

  Future<void> _loadConflicts() async {
    final lib = widget.library;
    if (lib == null) return;
    try {
      final c = await lib.conflicts();
      if (mounted) setState(() => _conflicts = c);
    } catch (_) {}
  }

  Future<void> _send() async {
    final lib = widget.library;
    if (lib == null) return;
    setState(() {
      _syncing = true;
      _sync = null;
      _error = null;
      _note = null;
    });
    try {
      await for (final p in lib.syncToHub()) {
        if (mounted) setState(() => _sync = p);
      }
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
      // A revoked device was told so; show the pairing form again.
      await _refresh();
    } finally {
      if (mounted) setState(() => _syncing = false);
      await _loadConflicts();
    }
  }

  Future<void> _resolve(String assetId, bool sendAsNew) async {
    final lib = widget.library;
    if (lib == null) return;
    try {
      await lib.resolveConflict(assetId, sendAsNew: sendAsNew);
    } catch (e) {
      setState(() => _error = '$e');
    }
    await _loadConflicts();
  }

  List<Widget> _protectSection(BuildContext context) {
    final p = _protection;
    final title = Text(
      'Protect my library',
      style: Theme.of(context).textTheme.titleMedium,
    );
    final error = _protectionError == null
        ? null
        : Text(
            _protectionError!,
            key: const Key('protect-error'),
            style: const TextStyle(color: Colors.red),
          );
    final cancel = TextButton(
      key: const Key('protect-cancel'),
      onPressed: _resetProtection,
      child: const Text('Cancel'),
    );
    List<Widget> body;
    if (_step == 'disclosure') {
      body = [
        Text(
          widget.hub.protectionDisclosure(),
          key: const Key('protect-disclosure'),
        ),
        CheckboxListTile(
          key: const Key('protect-accept'),
          value: _accepted,
          onChanged: (v) => setState(() => _accepted = v ?? false),
          title: const Text('I understand'),
          controlAffinity: ListTileControlAffinity.leading,
        ),
        Wrap(
          spacing: 8,
          children: [
            FilledButton(
              key: const Key('protect-show-code'),
              onPressed: _accepted ? _showCode : null,
              child: const Text('Show my Recovery_Code'),
            ),
            cancel,
          ],
        ),
      ];
    } else if (_step == 'code') {
      body = [
        const Text(
          'This is your Recovery_Code. It is shown only this once. Write it down and keep it '
          'in two separate safe places. With the Hub\'s backup, it is the only way to read your '
          'backup copies if the Hub is lost.',
        ),
        const SizedBox(height: 8),
        SelectableText(
          _shownCode ?? '',
          key: const Key('protect-code'),
          style: const TextStyle(
            fontFamily: 'monospace',
            fontSize: 20,
            letterSpacing: 1.2,
          ),
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          children: [
            FilledButton(
              key: const Key('protect-wrote-it'),
              onPressed: () => setState(() {
                _shownCode = null;
                _step = 'retype';
              }),
              child: const Text('I wrote it down'),
            ),
            cancel,
          ],
        ),
      ];
    } else if (_step == 'retype') {
      body = [
        const Text(
          'Type the Recovery_Code from what you wrote down. Dashes, spaces and capitals do '
          'not matter.',
        ),
        TextField(
          key: const Key('protect-retype'),
          controller: _retype,
          autocorrect: false,
          enableSuggestions: false,
          decoration: const InputDecoration(labelText: 'Recovery_Code'),
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          children: [
            FilledButton(
              key: const Key('protect-confirm'),
              onPressed: _confirmCode,
              child: const Text('Turn on protection'),
            ),
            cancel,
          ],
        ),
      ];
    } else if (p == null) {
      body = [if (error == null) const Text('Checking the Hub…')];
    } else if (p.state == 'enabled') {
      body = [
        Text(
          'Protection is on. Backup key ${p.keyId ?? ''}.',
          key: const Key('protect-enabled'),
        ),
        Text(
          p.message ??
              'An item is Protected (Standard) when the Hub has verified its copy and its '
                  'encrypted interim backup copy and this device holds the Hub\'s signed receipt.',
        ),
      ];
    } else if (p.state == 'ready') {
      body = [
        const Text(
          'The Hub has a backup target that qualifies. Turn on protection to send new items: '
          'the Hub accepts them only when it can back them up.',
        ),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton.icon(
            key: const Key('protect-start'),
            onPressed: () => setState(() {
              _step = 'disclosure';
              _accepted = false;
              _protectionError = null;
            }),
            icon: const Icon(Icons.lock_outline),
            label: const Text('Protect my library'),
          ),
        ),
      ];
    } else {
      body = [
        Text(
          p.message ?? 'The Hub has no backup target that qualifies yet.',
          key: const Key('protect-no-target'),
        ),
        const Text(
          'Until then the Hub accepts no new items, so that nothing valuable sits on one '
          'copy only.',
        ),
      ];
    }
    return [const Divider(height: 32), title, ...body, ?error];
  }

  List<Widget> _sendSection(BuildContext context) {
    final p = _sync;
    return [
      const Divider(height: 32),
      Text(
        'Send this library to the Hub',
        style: Theme.of(context).textTheme.titleMedium,
      ),
      const Text(
        'Photos and videos are copied to the Hub and stay on this device. Vault items stay '
        'on this device until Vault encryption exists. Being at the Hub does not mean '
        'protected: an item is Protected when the Hub has verified its copy and its encrypted '
        'backup copy, and this device holds the Hub\'s signed receipt.',
      ),
      const SizedBox(height: 8),
      Align(
        alignment: Alignment.centerLeft,
        child: FilledButton.icon(
          key: const Key('hub-send'),
          onPressed: _syncing ? null : _send,
          icon: const Icon(Icons.cloud_upload_outlined),
          label: const Text('Send to the Hub'),
        ),
      ),
      if (p != null) ...[
        const SizedBox(height: 8),
        LinearProgressIndicator(
          value: p.total == 0 ? (p.finished ? 1 : null) : p.done / p.total,
        ),
        Text(
          '${p.done} of ${p.total} · at the Hub now ${p.committed} · '
          'not sent ${p.failed} · to decide ${p.conflicts} · '
          'newly protected ${p.receipts}',
          key: const Key('hub-send-count'),
        ),
        if (p.reconciled)
          const Text(
            'This device had been away a long time and caught up with the Hub first.',
          ),
        if (p.finished) Text('Finished', key: const Key('hub-send-finished')),
        for (final f in p.failures) Text('${f.fileName}: ${f.reason}'),
      ],
      if (_conflicts.isNotEmpty) ...[
        const SizedBox(height: 16),
        Text(
          'Deleted at the Hub',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const Text(
          'These items were deleted at the Hub but this device has them, or has a new '
          'revision of them. Nothing is deleted here. Choose what happens next.',
        ),
        for (final c in _conflicts)
          ListTile(
            key: Key('conflict-${c.assetId}'),
            title: Text(c.fileName),
            subtitle: Text(c.note),
            trailing: Wrap(
              spacing: 8,
              children: [
                TextButton(
                  key: Key('conflict-new-${c.assetId}'),
                  onPressed: () => _resolve(c.assetId, true),
                  child: const Text('Send as a new item'),
                ),
                TextButton(
                  key: Key('conflict-keep-${c.assetId}'),
                  onPressed: () => _resolve(c.assetId, false),
                  child: const Text('Keep only on this device'),
                ),
              ],
            ),
          ),
      ],
    ];
  }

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
    if (widget.library == null)
      const Text('Open a library to send it to the Hub.'),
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
    ..._protectSection(context),
    if (widget.library != null) ..._sendSection(context),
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
