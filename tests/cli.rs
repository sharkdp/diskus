#![cfg(all(unix, feature = "cli"))]

use std::io;
use std::process::Command;

use tempfile::NamedTempFile;

#[test]
fn redirected_output_respects_explicit_size_format() -> io::Result<()> {
    let file = NamedTempFile::new()?;
    file.as_file().set_len(1_048_576)?;

    for (flags, expected) in [
        (&[][..], "1048576\n"),
        (&["--size-format=auto"][..], "1048576\n"),
        (&["--size-format=plain"][..], "1048576\n"),
        (&["--size-format=decimal"][..], "1.05 MB (1,048,576 bytes)\n"),
        (&["--size-format=binary"][..], "1 MiB (1,048,576 bytes)\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_diskus"))
            .arg("--apparent-size")
            .args(flags)
            .arg(file.path())
            .output()?;
        assert!(output.status.success(), "{:?}", output);
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.is_empty(), "{:?}", output);
    }

    Ok(())
}
