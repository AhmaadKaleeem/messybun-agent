use messy_bun::accounts::{self, Provider};

#[test]
fn profiles_are_isolated_directories_and_names_cannot_escape() {
    let root = std::env::temp_dir().join(format!("messy-bun-accounts-{}", std::process::id()));
    assert!(accounts::add(&root, Provider::Codex, "../escape").is_err());
    assert!(accounts::add(&root, Provider::Codex, "default").is_err());
    let work = accounts::add(&root, Provider::Codex, "work").unwrap();
    assert_eq!(
        accounts::home(&root, Provider::Codex, "work").unwrap(),
        Some(work)
    );
    assert_eq!(
        accounts::home(&root, Provider::Codex, "default").unwrap(),
        None
    );
    assert!(accounts::home(&root, Provider::Claude, "work").is_err());
    assert_eq!(accounts::list(&root).unwrap().len(), 3);
    std::fs::remove_dir_all(root).unwrap();
}
