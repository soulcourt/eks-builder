use std::path::{Path, PathBuf};
use crate::{
    lock,
    validator,
    binary,
    pipeline::build,
};
use crate::binary::metadata::ExtensionMetadata;
use crate::util::typealias::MetadataLock;

pub fn process_extension(
    ext_path: &PathBuf,
    project_root: &Path,
    lock: &mut MetadataLock,
    all_metadata: &mut Vec<ExtensionMetadata>,
    force: bool,
) {
    let metadata = match validator::validate_metadata(ext_path, project_root) {
        Some(m) => m,
        None => return,
    };

    all_metadata.push(metadata.clone());

    if !build::should_build(&metadata, project_root, lock, force) || !build::build_extension(ext_path) {
        return;
    }
    if let Err(e) = binary::generate::extension_binary(ext_path, &metadata, project_root, lock) {
        log::error!("Failed to generate binary for '{}': {}", metadata.extension.slug, e);
        return;
    }
    // Only a version that built goes in the lock, so a failed build is retried next run.
    if lock::reader::requires_build(&metadata, lock) {
        lock::manager::update_version(lock, &metadata);
        lock::writer::save(lock, project_root);
    }
}