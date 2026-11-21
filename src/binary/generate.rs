use std::{fs, io};
use crate::binary::payload;
use crate::binary::payload::create_directories;
use crate::{lock, util};
use std::path::{Path, PathBuf};
use std::process::Command;
use crate::binary::metadata::ExtensionMetadata;
use crate::util::constants;
use crate::util::typealias::MetadataLock;

/// Where an extension's `.eks` goes.
pub(crate) fn output_eks(project_root: &Path, id: &str) -> PathBuf {
	project_root.join("extensions").join(id).join(constants::EXTENSION_BINARY)
}

pub(crate) fn extension_binary(
	extension_path: &Path,
	metadata: &ExtensionMetadata,
	project_root: &Path,
	lock: &MetadataLock,
) -> io::Result<()> {
	let build_dir = extension_path.join(constants::TARGET_DIR);
	let payload_dir = build_dir.join("payload");

	let metadata_slug =  metadata.extension.slug.as_str();
	let metadata_entrypoint =  metadata.runtime.entrypoint.clone();

	let id = lock::reader::get_id(lock, metadata_slug)
		.ok_or_else(|| io::Error::other(format!("No ID found for slug '{}'", metadata_slug)))?;

	let output_eks = output_eks(project_root, &id);
	// Zipped beside the live one and swapped in at the end, so a failure keeps the old binary.
	let partial_eks = output_eks.with_extension("eks.partial");

	// Start clean: zip adds to an existing archive, and old payload files would ride along.
	let _ = fs::remove_dir_all(&payload_dir);
	let _ = fs::remove_file(&partial_eks);
	create_directories(&payload_dir, &output_eks);

	// --- Payload contents ---
	payload::copy_assets(extension_path, &payload_dir);
	payload::copy_resource(constants::METADATA_FILE, extension_path, &payload_dir);
	util::try_critical(metadata_slug, || {
		payload::create_extension_icon(extension_path, &payload_dir, project_root, &id, metadata_slug)
	})?;
	util::try_critical(metadata_slug, || {
		payload::copy_wasm(&payload_dir, &build_dir, extension_path, metadata_entrypoint)
	})?;

	let zip_status = Command::new("zip")
	    .arg("-qr")
	    .arg(&partial_eks)
	    .arg(".")
	    .current_dir(&payload_dir)
	    .status()
	    .expect("Failed to run zip command");

	if zip_status.success() {
		fs::rename(&partial_eks, &output_eks)
	} else {
		Err(io::Error::other("zip failed"))
	}
}