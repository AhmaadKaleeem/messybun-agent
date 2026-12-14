use std::fs;

use messy_bun::discovery::{Tool, find_in, version};

#[tokio::test]
#[cfg(windows)]
async fn a_package_manager_shim_is_found_and_reports_its_version() {
    let folder = std::env::temp_dir().join(format!("messy bun shim {}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("codex.cmd"),
        "@echo off\r\necho codex-cli 9.9.9\r\n",
    )
    .unwrap();
    let found = find_in(Tool::Codex, [folder.clone()]).unwrap();
    assert!(found.is_absolute());
    assert_eq!(version(&found).await.unwrap(), "codex-cli 9.9.9");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn relative_folders_are_ignored_and_a_missing_tool_says_how_to_get_it() {
    let error = find_in(Tool::Claude, [".".into()]).unwrap_err().to_string();
    assert!(error.contains("executable was not found"));
    assert!(error.contains("https://"));
}

// The app runs these, so only fixed official package names may appear.
#[test]
fn only_the_two_providers_can_be_installed_and_from_fixed_packages() {
    let id = |tool: Tool| tool.install_args().map(|args| args[2]);
    assert_eq!(id(Tool::Codex), Some("OpenAI.Codex"));
    assert_eq!(id(Tool::Claude), Some("Anthropic.ClaudeCode"));
    assert_eq!(id(Tool::Git), None);
    assert_eq!(id(Tool::Winget), None);
    let args = Tool::Codex.install_args().unwrap();
    assert!(!args.iter().any(|arg| arg.starts_with("--accept")));
}
