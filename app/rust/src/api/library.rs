//! The API the Flutter app calls (decision U3). Thin wrappers over `crate::session`; the types
//! are plain data, so no core type crosses the binding.

use crate::frb_generated::StreamSink;
pub use crate::session::{
    FailedFile, ImportProgress, LibraryInfo, MetadataCount, PostureInfo, RevisionInfo, TierInfo,
    TimelineItem, TimelinePage,
};

/// Opens (creating when new) the library in `dir`. `worker` overrides the parser worker path.
pub fn open_library(dir: String, worker: Option<String>) -> Result<LibraryInfo, String> {
    crate::session::open_library(&dir, worker.as_deref())
}

pub fn close_library() {
    crate::session::close_library()
}

#[flutter_rust_bridge::frb(sync)]
pub fn library_path() -> Option<String> {
    crate::session::library_path()
}

/// Imports a folder, sending a progress event after each file and a final one with `finished`.
pub fn import_folder(folder: String, sink: StreamSink<ImportProgress>) -> Result<(), String> {
    let progress = Box::new(move |p: ImportProgress| {
        let _ = sink.add(p);
    });
    crate::session::import_folder(&folder, progress).map(|_| ())
}

pub fn add_revision(asset_id: String, file: String) -> Result<u32, String> {
    crate::session::add_revision(&asset_id, &file)
}

pub fn timeline(cursor: Option<String>, limit: u32) -> Result<TimelinePage, String> {
    crate::session::timeline(cursor.as_deref(), limit)
}

pub fn revisions(asset_id: String) -> Result<Vec<RevisionInfo>, String> {
    crate::session::revisions(&asset_id)
}

pub fn posture() -> Result<PostureInfo, String> {
    crate::session::posture()
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}
