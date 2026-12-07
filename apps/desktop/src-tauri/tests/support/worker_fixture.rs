// Resolves the worker binary for tests.
//
// Three test suites launch `alphaforge-agent-worker`, and each used to carry its
// own copy of a path search. That duplication failed the same way three times:
// a restored CI cache or a zero-byte staging placeholder sat at the path the
// search looked for, `is_file()` accepted it, and the OS refused to run it. The
// error then read like a broken install rather than a stale artefact.
//
// One implementation, in an isolated target directory, removes both the
// duplication and the failure mode.

use std::path::{Path, PathBuf};

/// Builds (or reuses) the fixture worker and returns a path the OS will run.
///
/// `fixture_name` separates the target directory per test suite so two suites
/// running at once cannot race on the same build output.
pub fn worker_exe(fixture_name: &str) -> PathBuf {
    // Cargo sets this for the crate that owns the binary; use it when the file
    // is genuinely runnable.
    if let Ok(bin) = std::env::var("CARGO_BIN_EXE_alphaforge-agent-worker") {
        let path = PathBuf::from(bin);
        if is_executable(&path) {
            return path;
        }
    }

    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let out_dir = workspace
        .join("target")
        .join("test-fixtures")
        .join(fixture_name);

    let name = if cfg!(windows) {
        "alphaforge-agent-worker.exe"
    } else {
        "alphaforge-agent-worker"
    };
    let built = out_dir.join("debug").join(name);

    // Always invoke cargo rather than reusing whatever is on disk.
    //
    // An earlier version only built when the file was missing or not
    // executable, which meant a change to the worker's own dependencies (for
    // example adding a `tokenizers` feature) silently kept an old binary: the
    // file was present and runnable, so the check passed, and the tests then
    // exercised stale code. Cargo is incremental, so a no-op build costs
    // little; correctness is worth more than that.
    let status = std::process::Command::new(env!("CARGO"))
        .current_dir(&workspace)
        // A private target dir means no shared fingerprint from the host crate
        // can decide this artefact is fresh when it is not.
        .env("CARGO_TARGET_DIR", &out_dir)
        .args([
            "build",
            "-p",
            "agent-worker",
            "--bin",
            "alphaforge-agent-worker",
        ])
        .status()
        .expect("cargo build for the fixture worker must start");
    assert!(status.success(), "building alphaforge-agent-worker failed");

    assert!(
        is_executable(&built),
        "expected a runnable worker at {} after building it",
        built.display()
    );
    built
}

/// The directory containing the worker, for registries that resolve by search path.
pub fn worker_dir(fixture_name: &str) -> PathBuf {
    worker_exe(fixture_name)
        .parent()
        .map(Path::to_path_buf)
        .expect("worker path always has a parent")
}

/// True only for a non-empty file the OS would actually run.
///
/// A zero-byte staging placeholder satisfies `is_file()`, so the distinction
/// matters: the spawn failure it produces is easy to misread.
pub fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() == 0 {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_empty_and_non_file_paths() {
        assert!(!is_executable(Path::new("definitely-not-here")));

        let dir = std::env::temp_dir().join(format!("af-fixture-helper-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let empty = dir.join("empty-binary");
        std::fs::write(&empty, b"").unwrap();
        assert!(!is_executable(&empty), "zero bytes must not count");
        assert!(!is_executable(&dir), "a directory must not count");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
