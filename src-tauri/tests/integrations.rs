use beluga::integrations::{IntegrationManager, Terminal};
use std::os::unix::fs::PermissionsExt;

fn fixture() -> (std::path::PathBuf, IntegrationManager) {
    let home =
        std::path::PathBuf::from("/tmp").join(format!("beluga-it-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&home).unwrap();
    let binary = home.join("helper's path/beluga-term");
    std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
    std::fs::write(&binary, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    let manager = IntegrationManager::new(home.clone(), binary);
    (home, manager)
}

#[test]
fn install_is_scoped_idempotent_and_preserves_startup_bytes() {
    let (home, manager) = fixture();
    let original = "# 用户配置\nexport USER_SETTING='unchanged'\n";
    std::fs::write(home.join(".zshenv"), original).unwrap();
    manager.configure(Terminal::Iterm2, true).unwrap();
    let first = std::fs::read(home.join(".zshenv")).unwrap();
    assert!(String::from_utf8_lossy(&first).ends_with(original));
    assert!(manager.installed(Terminal::Iterm2).unwrap());
    assert!(!manager.installed(Terminal::Ghostty).unwrap());
    manager.configure(Terminal::Iterm2, true).unwrap();
    assert_eq!(first, std::fs::read(home.join(".zshenv")).unwrap());
    manager.configure(Terminal::Ghostty, true).unwrap();
    manager.configure(Terminal::Iterm2, false).unwrap();
    assert!(manager.installed(Terminal::Ghostty).unwrap());
    manager.configure(Terminal::Ghostty, false).unwrap();
    assert_eq!(
        original.as_bytes(),
        std::fs::read(home.join(".zshenv")).unwrap()
    );
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn interrupted_managed_block_is_rejected_without_touching_user_data() {
    let (home, manager) = fixture();
    let original = "# >>> Beluga >>>\nuser edits\n";
    std::fs::write(home.join(".zshenv"), original).unwrap();
    assert!(manager.configure(Terminal::Terminal, true).is_err());
    assert_eq!(
        original,
        std::fs::read_to_string(home.join(".zshenv")).unwrap()
    );
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn symlink_startup_file_is_preserved() {
    let (home, manager) = fixture();
    let target = home.join("dotfiles-zshenv");
    std::fs::write(&target, "# original\n").unwrap();
    std::os::unix::fs::symlink(&target, home.join(".zshenv")).unwrap();
    manager.configure(Terminal::Ghostty, true).unwrap();
    assert!(home.join(".zshenv").is_symlink());
    manager.configure(Terminal::Ghostty, false).unwrap();
    assert_eq!(std::fs::read_to_string(target).unwrap(), "# original\n");
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn special_startup_file_is_rejected_without_blocking_or_overwriting() {
    let (home, manager) = fixture();
    let startup = home.join(".zshenv");
    let listener = std::os::unix::net::UnixListener::bind(&startup).unwrap();
    assert!(manager.configure(Terminal::Ghostty, true).is_err());
    use std::os::unix::fs::FileTypeExt;
    assert!(std::fs::metadata(&startup).unwrap().file_type().is_socket());
    drop(listener);
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn missing_execute_permission_does_not_install_a_broken_entry() {
    let (home, manager) = fixture();
    std::fs::set_permissions(
        home.join("helper's path/beluga-term"),
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    assert!(manager.configure(Terminal::Ghostty, true).is_err());
    assert!(!home.join(".zshenv").exists());
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn terminal_identity_is_explicit() {
    assert_eq!(Terminal::from_program("iTerm.app"), Some(Terminal::Iterm2));
    assert_eq!(Terminal::from_program("ghostty"), Some(Terminal::Ghostty));
    assert_eq!(Terminal::from_program("Kaku"), Some(Terminal::Kaku));
    assert_eq!(
        Terminal::from_program("Apple_Terminal"),
        Some(Terminal::Terminal)
    );
    assert_eq!(Terminal::from_program("other"), None);
}

#[test]
fn grid_fallback_uses_actual_view_and_rejects_invalid_cursor() {
    use beluga::{
        geometry::{grid_caret, Rect},
        terminal_model::CursorGrid,
    };
    let view = Rect {
        x: -900.,
        y: 30.,
        width: 800.,
        height: 480.,
    };
    let grid = CursorGrid {
        column: 12,
        row: 23,
        columns: 80,
        rows: 24,
    };
    let caret = grid_caret(view, grid).unwrap();
    assert_eq!(
        (caret.x, caret.y, caret.width, caret.height),
        (-780., 490., 10., 20.)
    );
    assert!(grid_caret(view, CursorGrid { column: 80, ..grid }).is_none());
    assert!(grid_caret(view, CursorGrid { rows: 0, ..grid }).is_none());
}

#[test]
fn startup_entry_is_scoped_and_falls_through_when_app_is_offline() {
    use std::os::unix::net::UnixListener;
    let (home, manager) = fixture();
    manager.configure(Terminal::Ghostty, true).unwrap();
    let data = home.join("Library/Application Support/Beluga");
    let _listener = UnixListener::bind(data.join("broker.sock")).unwrap();
    let binary = home.join("helper's path/beluga-term");
    let marker = home.join("activated");
    std::fs::write(&binary, format!("#!/bin/sh\n[ \"$1\" = '--probe' ] && exit 0\nprintf '%s' \"$BELUGA_TERMINAL\" > {}\n", beluga::integrations::shell_quote(&marker.to_string_lossy()))).unwrap();
    let launch = |program: &str| {
        std::process::Command::new("/usr/bin/script")
            .args([
                "-q",
                "/dev/null",
                "/bin/zsh",
                "-i",
                "-c",
                "print ORIGINAL_SHELL",
            ])
            .env("HOME", &home)
            .env("TERM_PROGRAM", program)
            .env_remove("ZDOTDIR")
            .env_remove("BELUGA_ACTIVE")
            .env_remove("SSH_CONNECTION")
            .env_remove("TMUX")
            .env_remove("STY")
            .output()
            .unwrap()
    };
    assert!(launch("iTerm.app").status.success());
    assert!(!marker.exists());
    assert!(launch("ghostty").status.success());
    assert_eq!(std::fs::read_to_string(&marker).unwrap(), "ghostty");
    std::fs::remove_file(&marker).unwrap();
    std::fs::remove_file(data.join("broker.sock")).unwrap();
    let result = launch("ghostty");
    assert!(String::from_utf8_lossy(&result.stdout).contains("ORIGINAL_SHELL"));
    assert!(!marker.exists());
    std::fs::remove_dir_all(home).unwrap();
}
