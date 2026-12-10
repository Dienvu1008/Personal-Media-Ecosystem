// The UI shell (decision U6). StatefulWidgets and Future/StreamBuilder only (U7).
import 'package:flutter/material.dart';

import 'hub_api.dart';
import 'hub_view.dart';
import 'library_api.dart';

class PmeApp extends StatelessWidget {
  const PmeApp({
    super.key,
    required this.api,
    required this.dialogs,
    required this.hub,
  });

  final LibraryApi api;
  final Dialogs dialogs;
  final HubApi hub;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Personal Media',
      theme: ThemeData(useMaterial3: true, colorSchemeSeed: Colors.teal),
      home: HomePage(api: api, dialogs: dialogs, hub: hub),
    );
  }
}

String formatBytes(int bytes) {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  var v = bytes.toDouble();
  var i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return i == 0 ? '$bytes B' : '${v.toStringAsFixed(1)} ${units[i]}';
}

class HomePage extends StatefulWidget {
  const HomePage({
    super.key,
    required this.api,
    required this.dialogs,
    required this.hub,
  });

  final LibraryApi api;
  final Dialogs dialogs;
  final HubApi hub;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  LibraryInfo? _library;
  String? _error;
  int _tab = 0;
  int _generation = 0; // bumps after an import so the timeline reloads

  Future<void> _openLibrary() async {
    final dir = await widget.dialogs.pickFolder('Open library');
    if (dir == null) return;
    try {
      final info = await widget.api.open(dir);
      setState(() {
        _library = info;
        _error = null;
        _generation++;
      });
    } catch (e) {
      setState(() => _error = '$e');
    }
  }

  @override
  Widget build(BuildContext context) {
    final lib = _library;
    if (lib == null) {
      return Scaffold(
        body: Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                'No library is open',
                style: Theme.of(context).textTheme.titleLarge,
              ),
              const SizedBox(height: 16),
              FilledButton.icon(
                key: const Key('open-library'),
                onPressed: _openLibrary,
                icon: const Icon(Icons.folder_open),
                label: const Text('Open or create a library'),
              ),
              const SizedBox(height: 8),
              TextButton.icon(
                key: const Key('open-hub'),
                onPressed: () => Navigator.of(context).push(
                  MaterialPageRoute(
                    builder: (_) => Scaffold(
                      appBar: AppBar(title: const Text('Hub')),
                      body: HubView(hub: widget.hub),
                    ),
                  ),
                ),
                icon: const Icon(Icons.link),
                label: const Text('Pair with a Hub'),
              ),
              if (_error != null) ...[
                const SizedBox(height: 16),
                Text(_error!, style: const TextStyle(color: Colors.red)),
              ],
            ],
          ),
        ),
      );
    }
    final pages = [
      TimelinePageView(
        key: ValueKey('timeline-$_generation'),
        api: widget.api,
        dialogs: widget.dialogs,
      ),
      ImportView(
        api: widget.api,
        dialogs: widget.dialogs,
        onFinished: () => setState(() => _generation++),
      ),
      PostureView(key: ValueKey('posture-$_generation'), api: widget.api),
      HubView(hub: widget.hub, library: widget.api),
    ];
    return Scaffold(
      appBar: AppBar(
        title: Text(lib.path),
        actions: [
          IconButton(
            tooltip: 'Open another library',
            onPressed: _openLibrary,
            icon: const Icon(Icons.folder_open),
          ),
        ],
      ),
      body: Row(
        children: [
          NavigationRail(
            selectedIndex: _tab,
            labelType: NavigationRailLabelType.all,
            onDestinationSelected: (i) => setState(() => _tab = i),
            destinations: const [
              NavigationRailDestination(
                icon: Icon(Icons.photo_library),
                label: Text('Timeline'),
              ),
              NavigationRailDestination(
                icon: Icon(Icons.download),
                label: Text('Import'),
              ),
              NavigationRailDestination(
                icon: Icon(Icons.shield_outlined),
                label: Text('Protection'),
              ),
              NavigationRailDestination(
                icon: Icon(Icons.link),
                label: Text('Hub'),
              ),
            ],
          ),
          const VerticalDivider(width: 1),
          Expanded(
            child: Column(
              children: [
                if (lib.sandboxProblem != null)
                  MaterialBanner(
                    content: Text(
                      'Metadata cannot be read (${lib.sandboxProblem}). Files are still imported, with their file time.',
                    ),
                    actions: const [SizedBox.shrink()],
                  ),
                Expanded(child: pages[_tab]),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

// ---- timeline ---------------------------------------------------------------------------------

class TimelinePageView extends StatefulWidget {
  const TimelinePageView({super.key, required this.api, required this.dialogs});

  final LibraryApi api;
  final Dialogs dialogs;

  @override
  State<TimelinePageView> createState() => _TimelinePageViewState();
}

class _TimelinePageViewState extends State<TimelinePageView> {
  final List<TimelineItem> _items = [];
  String? _next;
  bool _loading = false;
  bool _done = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    if (_loading || _done) return;
    setState(() => _loading = true);
    try {
      final page = await widget.api.timeline(cursor: _next, limit: 100);
      setState(() {
        _items.addAll(page.items);
        _next = page.next;
        _done = page.next == null;
      });
    } catch (e) {
      setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  IconData _icon(String kind) => switch (kind) {
    'video' => Icons.movie_outlined,
    'raw photo' => Icons.camera_outlined,
    _ => Icons.image_outlined,
  };

  @override
  Widget build(BuildContext context) {
    if (_error != null) return Center(child: Text(_error!));
    if (_items.isEmpty && _loading) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_items.isEmpty) {
      return const Center(
        child: Text('The library is empty. Import a folder.'),
      );
    }
    return ListView.builder(
      itemCount: _items.length + (_done ? 0 : 1),
      itemBuilder: (context, i) {
        if (i == _items.length) {
          return Center(
            child: TextButton(
              key: const Key('load-more'),
              onPressed: _load,
              child: const Text('Load more'),
            ),
          );
        }
        final it = _items[i];
        final when = it.capturedAt == null
            ? 'no date'
            : '${it.capturedAt} (${it.capturedLabel})';
        final details = [
          formatBytes(it.size),
          if (it.durationMs != null)
            '${(it.durationMs! / 1000).toStringAsFixed(1)} s',
          if (it.width != null) '${it.width}×${it.height}',
          if (it.metadata != null) it.metadata!,
          if (it.revisions > 1) '${it.revisions} revisions',
        ].join(' · ');
        return ListTile(
          // Thumbnails are not generated in this phase (T3): a placeholder per kind.
          leading: Icon(_icon(it.kind), size: 40),
          title: Text(it.fileName),
          subtitle: Text('$when\n$details'),
          isThreeLine: true,
          onTap: () => Navigator.of(context).push(
            MaterialPageRoute(
              builder: (_) =>
                  AssetView(api: widget.api, dialogs: widget.dialogs, item: it),
            ),
          ),
        );
      },
    );
  }
}

// ---- one asset and its revisions --------------------------------------------------------------

class AssetView extends StatefulWidget {
  const AssetView({
    super.key,
    required this.api,
    required this.dialogs,
    required this.item,
  });

  final LibraryApi api;
  final Dialogs dialogs;
  final TimelineItem item;

  @override
  State<AssetView> createState() => _AssetViewState();
}

class _AssetViewState extends State<AssetView> {
  late Future<List<RevisionInfo>> _revisions;
  late Future<AssetHubState> _hub;
  String? _message;

  @override
  void initState() {
    super.initState();
    _revisions = widget.api.revisions(widget.item.assetId);
    _hub = widget.api.assetHubState(widget.item.assetId);
  }

  Future<void> _setPrivacy(String privacy) async {
    try {
      await widget.api.setPrivacy(widget.item.assetId, privacy);
      setState(() {
        _message = switch (privacy) {
          'Hidden' => 'Hidden: it no longer appears in the timeline.',
          'Vault' => 'In the Vault: it no longer appears in the timeline and stays on this device.',
          _ => 'Visible in the timeline again.',
        };
        _hub = widget.api.assetHubState(widget.item.assetId);
      });
    } catch (e) {
      setState(() => _message = 'Not changed: $e');
    }
  }

  static String hubText(AssetHubState s) {
    if (s.privacy == 'Vault') return 'Stays on this device (Vault).';
    switch (s.hubState) {
      case 'tombstoned':
        return 'Deleted at the Hub. It is still here.';
      case 'trashed':
        return 'In the trash at the Hub.';
    }
    if (s.atHub == 0) return 'Not sent to the Hub yet.';
    final rest = s.revisions - s.atHub;
    final at =
        'At the Hub: ${s.atHub} of ${s.revisions} revisions'
        '${rest > 0 ? ', $rest waiting' : ''}.';
    // PR-3: "Protected" only with a verified receipt, never inferred from being at the Hub.
    final on = s.protectedAt == null
        ? ''
        : ', verified on ${dateText(s.protectedAt!)}';
    if (s.protected == 0) return '$at Not yet protected by a backup.';
    if (s.protected == s.revisions) {
      return 'Protected (Standard): Hub copy and interim backup copy$on.';
    }
    return '$at Protected (Standard): ${s.protected} of ${s.revisions} revisions$on.';
  }

  static String dateText(int unixSeconds) {
    final t = DateTime.fromMillisecondsSinceEpoch(unixSeconds * 1000).toLocal();
    String two(int v) => v.toString().padLeft(2, '0');
    return '${t.year}-${two(t.month)}-${two(t.day)}';
  }

  Future<void> _addRevision() async {
    final file = await widget.dialogs.pickFile('Add as revision');
    if (file == null) return;
    try {
      final n = await widget.api.addRevision(widget.item.assetId, file);
      setState(() {
        _message = 'Added as revision $n. The Original is unchanged.';
        _revisions = widget.api.revisions(widget.item.assetId);
      });
    } catch (e) {
      setState(() => _message = 'Not added: $e');
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(widget.item.fileName)),
      floatingActionButton: FloatingActionButton.extended(
        key: const Key('add-revision'),
        onPressed: _addRevision,
        icon: const Icon(Icons.add),
        label: const Text('Add revision'),
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (_message != null)
            Padding(padding: const EdgeInsets.all(16), child: Text(_message!)),
          FutureBuilder<AssetHubState>(
            future: _hub,
            builder: (context, snap) {
              final s = snap.data;
              if (s == null) return const SizedBox.shrink();
              return Padding(
                padding: const EdgeInsets.symmetric(horizontal: 16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(hubText(s), key: const Key('asset-hub-state')),
                    const SizedBox(height: 8),
                    SegmentedButton<String>(
                      key: const Key('asset-privacy'),
                      segments: const [
                        ButtonSegment(value: 'Normal', label: Text('Visible')),
                        ButtonSegment(value: 'Hidden', label: Text('Hidden')),
                        ButtonSegment(value: 'Vault', label: Text('Vault')),
                      ],
                      selected: {s.privacy},
                      onSelectionChanged: (v) => _setPrivacy(v.first),
                    ),
                  ],
                ),
              );
            },
          ),
          Expanded(
            child: FutureBuilder<List<RevisionInfo>>(
              future: _revisions,
              builder: (context, snap) {
                if (snap.hasError) return Center(child: Text('${snap.error}'));
                if (!snap.hasData) {
                  return const Center(child: CircularProgressIndicator());
                }
                return ListView(
                  children: [
                    for (final r in snap.data!)
                      ListTile(
                        leading: CircleAvatar(
                          child: Text('${r.revisionNumber}'),
                        ),
                        title: Text(
                          r.isOriginal
                              ? '${r.fileName} (Original)'
                              : r.fileName,
                        ),
                        subtitle: Text(
                          '${r.provenance} · ${formatBytes(r.size)} · ${r.contentHash.substring(0, 12)}…',
                        ),
                      ),
                  ],
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

// ---- import ---------------------------------------------------------------------------------

class ImportView extends StatefulWidget {
  const ImportView({
    super.key,
    required this.api,
    required this.dialogs,
    required this.onFinished,
  });

  final LibraryApi api;
  final Dialogs dialogs;
  final VoidCallback onFinished;

  @override
  State<ImportView> createState() => _ImportViewState();
}

class _ImportViewState extends State<ImportView> {
  String? _folder;
  ImportProgress? _progress;
  String? _error;
  bool _running = false;

  Future<void> _start() async {
    final folder = await widget.dialogs.pickFolder('Import this folder');
    if (folder == null) return;
    setState(() {
      _folder = folder;
      _progress = null;
      _error = null;
      _running = true;
    });
    try {
      await for (final p in widget.api.importFolder(folder)) {
        setState(() => _progress = p);
      }
      widget.onFinished();
    } catch (e) {
      setState(() => _error = '$e');
    } finally {
      if (mounted) setState(() => _running = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = _progress;
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        const Text(
          'Files are copied into the library and the source folder is never changed.',
        ),
        const SizedBox(height: 16),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton.icon(
            key: const Key('import-folder'),
            onPressed: _running ? null : _start,
            icon: const Icon(Icons.download),
            label: const Text('Choose a folder to import'),
          ),
        ),
        if (_folder != null) ...[const SizedBox(height: 16), Text(_folder!)],
        if (p != null) ...[
          const SizedBox(height: 16),
          LinearProgressIndicator(
            value: p.total == 0 ? null : p.done / p.total,
          ),
          const SizedBox(height: 8),
          Text('${p.done} of ${p.total} files', key: const Key('import-count')),
          Text(
            'Imported ${p.imported} · already in the library ${p.alreadyImported} · '
            'not media ${p.skippedNotMedia} · failed ${p.failed}',
          ),
          if (p.unparseable + p.unsupported > 0)
            Text(
              'Kept without metadata: ${p.unparseable + p.unsupported} (they are still preserved)',
            ),
          if (p.finished)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                'Finished',
                key: const Key('import-finished'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
            ),
          for (final f in p.failures) Text('${f.fileName}: ${f.reason}'),
        ],
        if (_error != null) ...[
          const SizedBox(height: 16),
          Text(_error!, style: const TextStyle(color: Colors.red)),
        ],
      ],
    );
  }
}

// ---- protection posture ---------------------------------------------------------------------

class PostureView extends StatelessWidget {
  const PostureView({super.key, required this.api});

  final LibraryApi api;

  @override
  Widget build(BuildContext context) {
    return FutureBuilder<PostureInfo>(
      future: api.posture(),
      builder: (context, snap) {
        if (snap.hasError) return Center(child: Text('${snap.error}'));
        if (!snap.hasData) {
          return const Center(child: CircularProgressIndicator());
        }
        final p = snap.data!;
        final t = Theme.of(context).textTheme;
        return ListView(
          padding: const EdgeInsets.all(24),
          children: [
            Text('How this library is protected', style: t.titleLarge),
            const SizedBox(height: 8),
            for (final s in p.statements)
              ListTile(
                leading: const Icon(Icons.warning_amber),
                title: Text(s),
              ),
            const Divider(),
            for (final tier in p.tiers)
              ListTile(
                leading: const Icon(Icons.shield_outlined),
                title: Text(
                  '${tier.tier}: ${tier.belowMinimum} of ${tier.assets} below the minimum',
                ),
                subtitle: Text(tier.reasons.join('; ')),
              ),
            const Divider(),
            Text(
              '${p.timelineAssets} photos and videos · ${p.otherFiles} other files · '
              '${p.storedObjects} stored objects, ${formatBytes(p.storedBytes)}',
            ),
            Text('Without a verified copy: ${p.withoutVerifiedCopy}'),
            Text('Last verification: ${p.newestVerification ?? 'never'}'),
            Text('Last consistency check: ${p.lastReconcile ?? 'never'}'),
            Text(
              'Audit log: ${p.auditEvents} events, ${p.auditChainOk ? 'intact' : 'DAMAGED'}',
              key: const Key('audit-state'),
            ),
          ],
        );
      },
    );
  }
}
