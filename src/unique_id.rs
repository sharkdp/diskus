use std::{fs::Metadata, io, path::Path};

#[derive(Eq, PartialEq, Hash)]
pub struct UniqueID {
    #[cfg(not(windows))]
    device: u64,
    #[cfg(not(windows))]
    inode: u64,
    #[cfg(windows)]
    path: std::path::PathBuf,
}

#[cfg(not(windows))]
fn metadata_id(metadata: &Metadata) -> UniqueID {
    use std::os::unix::fs::MetadataExt;

    UniqueID {
        device: metadata.dev(),
        inode: metadata.ino(),
    }
}

#[cfg(not(windows))]
pub fn generate_unique_id(metadata: &Metadata) -> Option<UniqueID> {
    use std::os::unix::fs::MetadataExt;

    // If the entry has more than one hard link, generate
    // a unique ID consisting of device and inode in order
    // not to count this entry twice.
    (metadata.is_file() && metadata.nlink() > 1).then(|| metadata_id(metadata))
}

#[cfg(windows)]
pub fn generate_unique_id(_metadata: &Metadata) -> Option<UniqueID> {
    // Windows-internal tools such as Powershell, Explorer or `dir` are not respecting hardlinks
    // or junction points when determining the size of a directory. `diskus` does the same and
    // counts such entries multiple times (on Unix systems, multiple hardlinks to a single file are
    // counted just once).
    //
    // See: https://github.com/sharkdp/diskus/issues/32
    None
}

#[cfg(not(windows))]
pub fn resolved_id(_path: &Path, metadata: &Metadata) -> io::Result<UniqueID> {
    Ok(metadata_id(metadata))
}

#[cfg(windows)]
pub fn resolved_id(path: &Path, _metadata: &Metadata) -> io::Result<UniqueID> {
    path.canonicalize().map(|path| UniqueID { path })
}
