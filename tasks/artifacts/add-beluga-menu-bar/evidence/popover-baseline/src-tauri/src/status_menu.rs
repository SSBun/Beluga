use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

pub fn show_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window
            .unminimize()
            .and_then(|_| window.show())
            .and_then(|_| window.set_focus())
        {
            eprintln!("Beluga 无法打开主窗口：{error}");
        }
    }
}

pub fn install(app: &tauri::AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "beluga-open", "打开 Beluga", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "beluga-quit", "退出 Beluga", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    TrayIconBuilder::with_id("beluga-status")
        .icon(tauri::include_image!("icons/menu-bar.png"))
        .icon_as_template(true)
        .tooltip("Beluga")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_main(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "beluga-open" => show_main(app),
            "beluga-quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
