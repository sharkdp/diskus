use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::symlink;

use tempfile::tempdir;

use diskus::DiskUsage;

#[test]
fn size_of_files_in_nested_directories() -> Result<(), Box<dyn Error>> {
    let tmp_dir = tempdir()?;

    // Create a 100-byte file at the root
    let file1_path = tmp_dir.path().join("file-100-byte");
    File::create(&file1_path)?.write_all(&[0u8; 100])?;

    // Create two nested directories and a 200-byte file inside
    let nested_dir = tmp_dir.path().join("dir1").join("dir2");
    fs::create_dir_all(&nested_dir)?;
    let file2_path = nested_dir.join("file-200-byte");
    File::create(&file2_path)?.write_all(&[0u8; 200])?;

    let result = DiskUsage::new(&[tmp_dir]).apparent_size().count();

    assert_eq!(result.size_in_bytes().expect("no errors"), 300);

    Ok(())
}

#[cfg(unix)]
#[test]
fn dereference_counts_targets_once_even_with_a_directory_cycle() -> Result<(), Box<dyn Error>> {
    let root = tempdir()?;
    let target = root.path().join("target");
    let alias = root.path().join("alias");
    fs::create_dir(&target)?;
    fs::write(target.join("data"), [0; 100])?;
    fs::hard_link(target.join("data"), target.join("hardlink"))?;
    symlink("data", target.join("link"))?;
    fs::write(target.join("standalone"), [0; 200])?;
    symlink("standalone", target.join("standalone-link"))?;
    symlink(".", target.join("cycle"))?;
    symlink("target", &alias)?;

    let result = DiskUsage::new([&target, &alias])
        .num_workers(2)
        .apparent_size()
        .dereference(true)
        .count();

    assert_eq!(result.size_in_bytes().expect("no errors"), 300);
    Ok(())
}

#[cfg(unix)]
#[test]
fn dereference_reports_broken_symlinks() -> Result<(), Box<dyn Error>> {
    let root = tempdir()?;
    let link = root.path().join("link");
    symlink("missing", &link)?;

    let usage = DiskUsage::new([&link]).num_workers(1).apparent_size();
    assert_eq!(
        usage.count().size_in_bytes().expect("no errors"),
        fs::symlink_metadata(&link)?.len()
    );
    let followed = usage.dereference(true).count();
    assert!(matches!(followed.errors(), [diskus::Error::NoMetadataForPath(path)] if path == &link));
    Ok(())
}

#[cfg(all(unix, feature = "cli"))]
#[test]
fn dereference_cli_follows_links() -> Result<(), Box<dyn Error>> {
    let root = tempdir()?;
    let link = root.path().join("link");
    fs::write(root.path().join("data"), [0; 100])?;
    symlink("data", &link)?;

    for flag in ["-L", "--dereference"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_diskus"))
            .args(["-j", "1", "-b", flag])
            .arg(&link)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"100\n");
        assert!(output.stderr.is_empty(), "{output:?}");
    }
    Ok(())
}
