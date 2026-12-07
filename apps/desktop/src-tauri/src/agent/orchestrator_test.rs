// Tests for AgentOrchestrator integration.

#[cfg(test)]
mod tests {
    use agent_core::broker::{ProviderBroker, ToolBroker};
    use agent_core::manager::SupervisorManager;
    use agent_core::manifest::{WorkerManifest, WorkerRegistry};
    use std::path::PathBuf;

    /// Resolves the fixture worker, building it into a private target dir.
    ///
    /// The previous version searched `target/` by name. A restored CI cache or a
    /// zero-byte staging placeholder satisfies that search and then fails at
    /// spawn time, which is why this test broke on CI while passing locally.
    /// Building into its own directory removes the dependency on what happens
    /// to be on disk.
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
            .join("orchestrator");

        let name = if cfg!(windows) {
            "alphaforge-agent-worker.exe"
        } else {
            "alphaforge-agent-worker"
        };
        let built = out_dir.join("debug").join(name);

        // Always build: a presence-and-executable check would reuse a stale
        // binary after the worker's dependencies changed. Cargo is incremental,
        // so an unchanged tree rebuilds in well under a second.
        let status = std::process::Command::new(env!("CARGO"))
            .current_dir(&workspace)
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
            is_runnable(&built),
            "expected a runnable worker at {} after building it",
            built.display()
        );
        built
    }

    /// True only for a non-empty file the OS would actually run.
    fn is_runnable(path: &std::path::Path) -> bool {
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
    async fn test_orchestrator_components_initialization() {
        let mut registry = WorkerRegistry::new();
        let mut manifest = WorkerManifest::fixture_worker();
        manifest.id = "orch-test-fixture".into();
        registry.register(manifest);
        registry.add_search_path(get_worker_exe_path().parent().unwrap().to_path_buf());

        let supervisor_manager = std::sync::Arc::new(SupervisorManager::new(registry, 4));
        let provider_broker = std::sync::Arc::new(ProviderBroker::new());
        let _tool_broker = std::sync::Arc::new(ToolBroker::new());

        assert_eq!(supervisor_manager.active_count(), 0);
        assert_eq!(provider_broker.total_tokens_used(), 0);

        // Verify spawning a worker through the manager
        let sup = supervisor_manager
            .spawn_worker("orch-run-1", "orch-test-fixture")
            .await;
        assert!(sup.is_ok());
        assert_eq!(supervisor_manager.active_count(), 1);

        supervisor_manager.shutdown_all().await;
        assert_eq!(supervisor_manager.active_count(), 0);
    }
}
