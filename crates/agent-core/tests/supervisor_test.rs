use agent_core::launch::LaunchSpec;
use agent_core::manager::SupervisorManager;
use agent_core::manifest::{WorkerManifest, WorkerRegistry};
use agent_core::supervisor::WorkerSupervisor;
use agent_protocol::fixture::ProtocolFixture;
use agent_protocol::messages::*;
use std::path::PathBuf;
use tempfile::tempdir;

/// Resolves the fixture worker binary, building it into a private directory.
///
/// `agent-core` does not depend on `agent-worker`, so cargo never sets
/// `CARGO_BIN_EXE_*` here and the binary may be absent when only this package is
/// tested. Searching `target/` for it was fragile: a restored CI cache or a
/// zero-byte staging placeholder can occupy that path, and the failure then
/// surfaces at spawn time as `PermissionDenied` ("not a valid application")
/// rather than a clear "missing binary".
///
/// Building into its own target directory sidesteps every one of those cases:
/// the artefact this test launches is the one it just produced.
fn get_worker_exe_path() -> PathBuf {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let out_dir = workspace
        .join("target")
        .join("test-fixtures")
        .join("agent-worker");

    let name = if cfg!(windows) {
        "alphaforge-agent-worker.exe"
    } else {
        "alphaforge-agent-worker"
    };
    let built = out_dir.join("debug").join(name);

    // Reuse a previous build when it is a real executable; otherwise rebuild.
    // A cached or placeholder file that is empty or lacks the exec bit is not
    // accepted, since that is precisely the state that broke these tests.
    if !is_executable(&built) {
        let status = std::process::Command::new(env!("CARGO"))
            .current_dir(&workspace)
            // Isolating the target dir means no shared fingerprint can decide
            // this artefact is fresh when it is not.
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
    }

    assert!(
        is_executable(&built),
        "expected a runnable worker at {} after building it",
        built.display()
    );
    built
}

/// True only for a non-empty file the OS would actually run.
fn is_executable(path: &std::path::Path) -> bool {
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

#[tokio::test]
async fn test_worker_supervisor_full_lifecycle() {
    let run_id = "test-sup-run-001";
    let manifest = WorkerManifest::fixture_worker();
    let temp_dir = tempdir().unwrap();

    let mut spec = LaunchSpec::new(get_worker_exe_path(), temp_dir.path().to_path_buf());
    spec = spec
        .with_arg("--fixture-mode")
        .with_arg("success")
        .with_startup_timeout_ms(5000);

    let mut supervisor = WorkerSupervisor::new(run_id, manifest, spec, Some(temp_dir));

    supervisor.spawn().await.expect("Failed to spawn worker");

    let run_scope = RunScope {
        workspace_id: "ws-test".into(),
        task_id: "task-test".into(),
        session_id: None,
    };

    supervisor
        .perform_handshake(
            run_scope,
            vec!["research.read".into()],
            serde_json::json!({ "query": "Test research query" }),
            ProtocolFixture::FIXTURE_SCHEMA_ID,
        )
        .await
        .expect("Handshake failed");

    // Read progress frame
    let prog_frame = supervisor
        .read_typed_frame()
        .await
        .unwrap()
        .expect("Expected progress frame");
    assert_eq!(prog_frame.message_type, "run.progress");

    // Read result frame
    let result_frame = supervisor
        .read_typed_frame()
        .await
        .unwrap()
        .expect("Expected result frame");
    assert_eq!(result_frame.message_type, "run.result");

    let diag = supervisor.collect_diagnostics(true, Some("0".into()));
    assert_eq!(diag.run_id, run_id);
    assert!(diag.frames_received >= 3);
    assert!(diag.frames_sent >= 2);
}

#[tokio::test]
async fn test_worker_supervisor_cancellation() {
    let run_id = "test-sup-cancel-001";
    let manifest = WorkerManifest::fixture_worker();
    let temp_dir = tempdir().unwrap();

    let mut spec = LaunchSpec::new(get_worker_exe_path(), temp_dir.path().to_path_buf());
    spec = spec
        .with_arg("--fixture-mode")
        .with_arg("cancel")
        .with_startup_timeout_ms(5000);

    let mut supervisor = WorkerSupervisor::new(run_id, manifest, spec, Some(temp_dir));
    supervisor.spawn().await.unwrap();

    let run_scope = RunScope {
        workspace_id: "ws-test".into(),
        task_id: "task-test".into(),
        session_id: None,
    };

    supervisor
        .perform_handshake(run_scope, vec![], serde_json::json!({}), "schema")
        .await
        .unwrap();

    let _prog = supervisor.read_typed_frame().await.unwrap().unwrap();

    // Cancel gracefully
    supervisor.cancel_gracefully(2000).await.unwrap();
}

#[tokio::test]
async fn test_supervisor_manager_concurrency_limit() {
    let mut registry = WorkerRegistry::new();
    let mut fixture_manifest = WorkerManifest::fixture_worker();
    fixture_manifest.id = "test-fixture".into();
    registry.register(fixture_manifest);
    registry.add_search_path(get_worker_exe_path().parent().unwrap().to_path_buf());

    // Manager with max_concurrent = 2
    let manager = SupervisorManager::new(registry, 2);

    let sup1 = manager.spawn_worker("run-1", "test-fixture").await;
    assert!(sup1.is_ok());

    let sup2 = manager.spawn_worker("run-2", "test-fixture").await;
    assert!(sup2.is_ok());

    // Third should exceed concurrency limit
    let sup3 = manager.spawn_worker("run-3", "test-fixture").await;
    assert!(sup3.is_err());

    // Clean up
    manager.shutdown_all().await;
    assert_eq!(manager.active_count(), 0);
}
