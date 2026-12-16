#![cfg(windows)]
use std::time::Duration;

use messy_bun::process::{Spec, run_text, set_node_dir};

#[tokio::test]
async fn a_provider_process_finds_the_node_copy_after_the_persons_own_path() {
    let dir = std::env::temp_dir().join("messy-node-dir-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("messy-only-tool.cmd"), "@echo off\r\n").unwrap();
    set_node_dir(dir.clone());
    let system = std::env::var_os("SystemRoot").unwrap();
    let spec = Spec::new(
        std::path::Path::new(&system).join("System32/where.exe"),
        std::env::temp_dir(),
    )
    .args(["messy-only-tool"]);
    let found = run_text(&spec, "where", Duration::from_secs(20))
        .await
        .unwrap();
    assert!(
        found.to_lowercase().contains("messy-node-dir-test"),
        "{found}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
