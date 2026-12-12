use crate::geometry::Rect;
use serde_json::{json, Value};
use std::{path::PathBuf, time::Duration, sync::{Arc, atomic::{AtomicBool, Ordering}}};
use tauri::Manager;

mod macos;
use macos::current_drag_event;

pub const LABEL: &str = "permission-guide";
const WIDTH: f64 = 340.;
const HEIGHT: f64 = 394.;
static DRAG_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
struct DragPermit;
impl Drop for DragPermit {
    fn drop(&mut self) { DRAG_IN_PROGRESS.store(false, Ordering::Release); }
}


pub fn current_application() -> Result<PathBuf, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let bundle = executable
        .ancestors()
        .find(|p| p.extension().is_some_and(|s| s == "app"))
        .ok_or("请使用打包后的 Beluga.app 打开授权引导")?;
    let bundle = bundle.canonicalize().map_err(|e| e.to_string())?;
    if !bundle.is_dir() || !bundle.join("Contents/Info.plist").is_file() {
        return Err("当前应用包不完整，无法拖动".into());
    }
    Ok(bundle)
}

fn ensure_guide(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == LABEL {
        Ok(())
    } else {
        Err("该操作仅允许从授权引导浮窗调用".into())
    }
}

pub fn placement(settings: Option<Rect>, screen: Rect) -> (f64, f64) {
    let margin = 16.;
    let (mut x, y) = settings
        .map(|r| (r.x + r.width + margin, r.y + 30.))
        .unwrap_or((screen.x + screen.width - WIDTH - margin, screen.y + 100.));
    if x + WIDTH > screen.x + screen.width - margin {
        if let Some(r) = settings {
            x = r.x - WIDTH - margin;
        }
    }
    (
        x.clamp(
            screen.x + margin,
            (screen.x + screen.width - WIDTH - margin).max(screen.x + margin),
        ),
        y.clamp(
            screen.y + 32.,
            (screen.y + screen.height - HEIGHT - margin).max(screen.y + 32.),
        ),
    )
}

fn show(app: &tauri::AppHandle, settings: Option<Rect>) -> Result<(), String> {
    let guide = if let Some(window) = app.get_webview_window(LABEL) {
        window
    } else {
        tauri::WebviewWindowBuilder::new(
            app,
            LABEL,
            tauri::WebviewUrl::App("index.html?permission-guide=1".into()),
        )
        .title("Beluga")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .accept_first_mouse(true)
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?
    };
    let monitors = guide.available_monitors().map_err(|e| e.to_string())?;
    let selected = settings
        .and_then(|r| {
            monitors.iter().find(|m| {
                let p = m.position().to_logical::<f64>(m.scale_factor());
                let s = m.size().to_logical::<f64>(m.scale_factor());
                r.x + r.width / 2. >= p.x
                    && r.x + r.width / 2. < p.x + s.width
                    && r.y + r.height / 2. >= p.y
                    && r.y + r.height / 2. < p.y + s.height
            })
        })
        .cloned()
        .or_else(|| {
            app.get_webview_window("main")
                .and_then(|w| w.current_monitor().ok().flatten())
        })
        .or_else(|| monitors.first().cloned());
    if let Some(monitor) = selected {
        let p = monitor.position().to_logical::<f64>(monitor.scale_factor());
        let s = monitor.size().to_logical::<f64>(monitor.scale_factor());
        let (x, y) = placement(
            settings,
            Rect {
                x: p.x,
                y: p.y,
                width: s.width,
                height: s.height,
            },
        );
        guide
            .set_position(tauri::LogicalPosition::new(x, y))
            .map_err(|e| e.to_string())?;
    }
    guide.show().map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn open(app: tauri::AppHandle) -> Result<bool, String> {
    let status = tokio::task::spawn_blocking(|| {
        std::process::Command::new("/usr/bin/open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .status()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("系统未能打开辅助功能设置".into());
    }
    let mut settings = None;
    for _ in 0..15 {
        settings = crate::platform::system_settings_bounds();
        if settings.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let (tx, rx) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(show(&handle, settings));
    })
    .map_err(|e| e.to_string())?;
    rx.await.map_err(|e| e.to_string())??;
    Ok(crate::platform::trusted())
}

#[tauri::command]
pub fn permission_guide_info(window: tauri::WebviewWindow) -> Result<Value, String> {
    ensure_guide(&window)?;
    let bundle = current_application();
    Ok(
        json!({"granted":crate::platform::trusted(),"appPath":bundle.as_ref().ok(),"error":bundle.err()}),
    )
}

#[tauri::command]
pub fn close_permission_guide(window: tauri::WebviewWindow) -> Result<(), String> {
    ensure_guide(&window)?;
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn drag_current_application(window: tauri::WebviewWindow) -> Result<(), String> {
    ensure_guide(&window)?;
    let bundle = current_application()?;
    if DRAG_IN_PROGRESS.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return Err("A file drag is already active; release the mouse or press Escape".into());
    }
    let permit = Arc::new(DragPermit);
    let app = window.app_handle().clone();
    let (tx, rx) = tokio::sync::oneshot::channel();
    let reply = std::sync::Arc::new(parking_lot::Mutex::new(Some(tx)));
    app.run_on_main_thread(move || {
        let completion = reply.clone();
        let completed_permit = parking_lot::Mutex::new(Some(permit.clone()));
        let result = (|| {
            if !current_drag_event(&window) {
                return Err("请按住应用图标并拖动".to_string());
            }
            let icon = crate::platform::application_drag_icon(&bundle.to_string_lossy())
                .ok_or("无法读取当前应用图标")?;
            if !current_drag_event(&window) {
                return Err("鼠标已松开，请重新拖动应用图标".to_string());
            }
            macos::start_drag(
                &window, bundle, icon,
                move || {
                    drop(completed_permit.lock().take());
                    if let Some(tx) = completion.lock().take() {
                        let _ = tx.send(Ok(()));
                    }
                },
            )
        })();
        if let Err(error) = result {
            if let Some(tx) = reply.lock().take() {
                let _ = tx.send(Err(error));
            }
        }
    })
    .map_err(|e| e.to_string())?;
    tokio::time::timeout(Duration::from_secs(30), rx).await
        .map_err(|_| "File drag did not finish; release the mouse or press Escape".to_string())?
        .map_err(|e| e.to_string())?
}
