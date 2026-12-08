// The two seams the widgets depend on: the library (Rust core) and the file dialogs. Widget
// tests replace both with fakes (decision U8).
import 'package:file_selector/file_selector.dart' as fs;

import 'rust/api/library.dart' as rust;
import 'rust/session.dart';

export 'rust/session.dart';

abstract class LibraryApi {
  Future<LibraryInfo> open(String dir);
  Stream<ImportProgress> importFolder(String folder);
  Future<TimelinePage> timeline({String? cursor, int limit = 100});
  Future<List<RevisionInfo>> revisions(String assetId);
  Future<int> addRevision(String assetId, String file);
  Future<PostureInfo> posture();

  /// Sends the open library to the paired Hub (02.2).
  Stream<SyncProgressInfo> syncToHub();
  Future<void> setPrivacy(String assetId, String privacy);
  Future<AssetHubState> assetHubState(String assetId);
  Future<List<ConflictInfo>> conflicts();
  Future<void> resolveConflict(String assetId, {required bool sendAsNew});
}

class RustLibraryApi implements LibraryApi {
  const RustLibraryApi();

  @override
  Future<LibraryInfo> open(String dir) => rust.openLibrary(dir: dir);

  @override
  Stream<ImportProgress> importFolder(String folder) =>
      rust.importFolder(folder: folder);

  @override
  Future<TimelinePage> timeline({String? cursor, int limit = 100}) =>
      rust.timeline(cursor: cursor, limit: limit);

  @override
  Future<List<RevisionInfo>> revisions(String assetId) =>
      rust.revisions(assetId: assetId);

  @override
  Future<int> addRevision(String assetId, String file) =>
      rust.addRevision(assetId: assetId, file: file);

  @override
  Future<PostureInfo> posture() => rust.posture();

  @override
  Stream<SyncProgressInfo> syncToHub() => rust.syncToHub();

  @override
  Future<void> setPrivacy(String assetId, String privacy) =>
      rust.setPrivacy(assetId: assetId, privacy: privacy);

  @override
  Future<AssetHubState> assetHubState(String assetId) =>
      rust.assetHubState(assetId: assetId);

  @override
  Future<List<ConflictInfo>> conflicts() => rust.syncConflicts();

  @override
  Future<void> resolveConflict(String assetId, {required bool sendAsNew}) =>
      rust.resolveConflict(assetId: assetId, sendAsNew: sendAsNew);
}

abstract class Dialogs {
  Future<String?> pickFolder(String title);
  Future<String?> pickFile(String title);
}

class SystemDialogs implements Dialogs {
  const SystemDialogs();

  @override
  Future<String?> pickFolder(String title) =>
      fs.getDirectoryPath(confirmButtonText: title);

  @override
  Future<String?> pickFile(String title) async =>
      (await fs.openFile(confirmButtonText: title))?.path;
}
