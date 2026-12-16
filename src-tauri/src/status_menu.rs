use serde::Deserialize;
use tauri::Manager;

mod macos;

pub const LABEL: &str = "status-menu";
const WIDTH: f64 = 280.;
const HEIGHT: f64 = 186.;

fn ensure_menu(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == LABEL {
        Ok(())
    } else {
        Err("该操作仅允许从状态菜单调用".into())
    }
}

pub fn show_main(app: &tauri::AppHandle) {
    let handle = app.clone();
    if let Err(error) = app.run_on_main_thread(move || {
        macos::hide();
        if let Some(window) = handle.get_webview_window("main") {
            if let Err(error) = window
                .unminimize()
                .and_then(|_| window.show())
                .and_then(|_| window.set_focus())
            {
                eprintln!("Beluga 无法打开主窗口：{error}");
            }
        }
    }) {
        eprintln!("Beluga 无法打开主窗口：{error}");
    }
}

pub fn hide() {
    macos::hide();
}

pub fn shutdown() {
    macos::shutdown();
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuAction {
    Settings,
    Quit,
    Hide,
}

#[tauri::command]
pub fn status_menu_action(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: MenuAction,
) -> Result<(), String> {
    ensure_menu(&window)?;
    match action {
        MenuAction::Settings => app
            .run_on_main_thread({
                let handle = app.clone();
                move || {
                    macos::hide();
                    // Release the panel's key status before activating the main window.
                    dispatch2::DispatchQueue::main().exec_async(move || {
                        if let Some(window) = handle.get_webview_window("main") {
                            if let Err(error) = macos::present_settings(&window) {
                                eprintln!("Beluga 无法打开主窗口：{error}");
                            }
                        }
                    });
                }
            })
            .map_err(|e| e.to_string())?,
        MenuAction::Quit => app.exit(0),
        MenuAction::Hide => app
            .run_on_main_thread(macos::hide)
            .map_err(|e| e.to_string())?,
    }
    Ok(())
}

pub fn install(app: &tauri::AppHandle) -> tauri::Result<()> {
    let window = tauri::WebviewWindowBuilder::new(
        app,
        LABEL,
        tauri::WebviewUrl::App("index.html?status-menu=1".into()),
    )
    .title("Beluga")
    .inner_size(WIDTH, HEIGHT)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .skip_taskbar(true)
    .focused(false)
    .accept_first_mouse(true)
    .visible(false)
    .build()?;
    let handle = app.clone();
    window.with_webview(move |webview| {
        let mtm = objc2_foundation::MainThreadMarker::new().expect("main-thread webview callback");
        // The pointer is borrowed only during the callback. AppKit retains the
        // view when adding it to the native content hierarchy.
        let view = unsafe { &*webview.inner().cast::<objc2_app_kit::NSView>() };
        macos::install(handle, view, mtm);
    })?;
    Ok(())
}
