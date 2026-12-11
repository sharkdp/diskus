#![cfg(all(unix, feature = "cli"))]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

#[test]
fn accepts_non_utf8_path_arguments() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(OsStr::from_bytes(b"file-\xff"));
    fs::write(&path, b"123")?;

    let output = Command::new(env!("CARGO_BIN_EXE_diskus"))
        .args(["-b", "-j", "1"])
        .arg(path)
        .output()?;

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"3\n");
    Ok(())
}
