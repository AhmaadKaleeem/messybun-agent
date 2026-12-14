use messy_bun::codex;
use messy_bun::discovery::{self, Tool};

#[tokio::test]
#[ignore = "uses the installed Codex CLI and winget; no model turn"]
async fn the_installed_codex_answers_through_its_shim() {
    let exe = discovery::find(Tool::Codex).unwrap();
    println!("{}", exe.display());
    println!("{}", discovery::version(&exe).await.unwrap());
    let folder = std::env::temp_dir();
    let state = codex::probe(&exe, &folder, None).await.unwrap();
    println!("account: {}", state.label());
    let models = codex::models(&exe, &folder, None).await;
    println!("models: {models:?}");
    println!(
        "winget: {}",
        discovery::find(Tool::Winget).unwrap().display()
    );
}
