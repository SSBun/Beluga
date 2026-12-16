use parking_lot::Mutex;
use serde::Serialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::{oneshot, Mutex as AsyncMutex};

pub const LABEL: &str = "updater";
const EVENT: &str = "app-update-changed";

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Idle,
    Checking,
    Available,
    Downloading,
    Verifying,
    Ready,
    Installing,
    Current,
    Error,
    Unconfigured,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    revision: u64,
    phase: Phase,
    current_version: String,
    version: Option<String>,
    notes: Option<String>,
    downloaded: u64,
    total: Option<u64>,
    auto_update: bool,
    error: Option<String>,
    retry: &'static str,
}

struct Inner {
    view: Snapshot,
    update: Option<Update>,
    bytes: Option<Arc<Vec<u8>>>,
    cancel: Option<oneshot::Sender<()>>,
    background_download: bool,
    quitting: bool,
}

pub struct UpdaterState {
    inner: Mutex<Inner>,
    // A single operation owns the candidate and downloaded bytes at a time.
    operation: AsyncMutex<()>,
}

fn ensure_window(window: &tauri::WebviewWindow, panel_only: bool) -> Result<(), String> {
    if window.label() == LABEL || (!panel_only && matches!(window.label(), "main" | "status-menu"))
    {
        Ok(())
    } else {
        Err("Update commands are not available to this window".into())
    }
}

fn emit(app: &tauri::AppHandle, view: &Snapshot) {
    for label in [LABEL, "main"] {
        let _ = app.emit_to(label, EVENT, view);
    }
}

fn change(app: &tauri::AppHandle, edit: impl FnOnce(&mut Inner)) {
    let state = app.state::<UpdaterState>();
    let mut inner = state.inner.lock();
    edit(&mut inner);
    inner.view.revision += 1;
    emit(app, &inner.view);
}

fn configuration_ready(app: &tauri::AppHandle) -> bool {
    app.config().plugins.0.get("updater").is_some_and(|value| {
        !value["pubkey"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .is_empty()
            && value["endpoints"].as_array().is_some_and(|urls| {
                !urls.is_empty()
                    && urls.iter().all(|value| {
                        value
                            .as_str()
                            .and_then(|url| tauri::Url::parse(url).ok())
                            .is_some_and(|url| url.scheme() == "https")
                    })
            })
    })
}

async fn show(app: &tauri::AppHandle) -> Result<(), String> {
    let (tx, rx) = oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        crate::status_menu::hide();
        let result = handle
            .get_webview_window(LABEL)
            .ok_or_else(|| "The update window is unavailable".to_string())
            .and_then(|window| {
                window
                    .unminimize()
                    .and_then(|_| window.show())
                    .and_then(|_| window.set_focus())
                    .map_err(|error| error.to_string())
            });
        let _ = tx.send(result);
    })
    .map_err(|error| error.to_string())?;
    rx.await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn update_status(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Snapshot, String> {
    ensure_window(&window, false)?;
    Ok(app.state::<UpdaterState>().inner.lock().view.clone())
}

#[tauri::command]
pub fn set_auto_update(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    enabled: bool,
) -> Result<Snapshot, String> {
    ensure_window(&window, false)?;
    let state = app.state::<UpdaterState>();
    let view = {
        let mut inner = state.inner.lock();
        if inner.quitting || inner.view.phase == Phase::Installing {
            return Err("Installation is already in progress".into());
        }
        crate::app::save_auto_update(&app, enabled)?;
        inner.view.auto_update = enabled;
        if !enabled && inner.background_download {
            if let Some(cancel) = inner.cancel.take() {
                let _ = cancel.send(());
            }
        }
        inner.view.revision += 1;
        emit(&app, &inner.view);
        inner.view.clone()
    };
    if enabled {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            check(&handle, false).await;
        });
    }
    Ok(view)
}

#[tauri::command]
pub async fn open_update_panel(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    ensure_window(&window, false)?;
    show(&app).await?;
    tauri::async_runtime::spawn(async move {
        check(&app, true).await;
    });
    Ok(())
}

#[tauri::command]
pub async fn check_app_update(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    ensure_window(&window, true)?;
    check(&app, true).await;
    Ok(())
}

async fn check(app: &tauri::AppHandle, manual: bool) {
    let state = app.state::<UpdaterState>();
    // A preference change during a manual check must see its result.
    let _operation = if manual {
        let Ok(guard) = state.operation.try_lock() else {
            return;
        };
        guard
    } else {
        state.operation.lock().await
    };
    let (phase, retry) = {
        let inner = state.inner.lock();
        if inner.quitting || (!manual && !inner.view.auto_update) {
            return;
        }
        (inner.view.phase, inner.view.retry)
    };
    if matches!(phase, Phase::Ready | Phase::Installing)
        || (phase == Phase::Error && retry == "install")
    {
        return;
    }
    if phase == Phase::Available || (phase == Phase::Error && retry == "download") {
        if !manual {
            let _ = download(app.clone(), true).await;
        }
        return;
    }
    if !configuration_ready(app) {
        if manual {
            change(app, |inner| {
                inner.view.phase = Phase::Unconfigured;
                inner.view.error = None;
                inner.view.retry = "check";
            });
        }
        return;
    }
    change(app, |inner| {
        inner.view.phase = Phase::Checking;
        inner.view.error = None;
        inner.view.retry = "check";
        inner.view.version = None;
        inner.view.notes = None;
        inner.view.downloaded = 0;
        inner.view.total = None;
        inner.update = None;
        inner.bytes = None;
    });
    let result = async {
        app.updater_builder()
            .timeout(Duration::from_secs(30))
            .configure_client(|client| client.https_only(true))
            .build()?
            .check()
            .await
    }
    .await;
    match result {
        Ok(Some(mut update)) => {
            if update.download_url.scheme() != "https" {
                fail(
                    app,
                    "check",
                    "The update download URL must use HTTPS".into(),
                );
                return;
            }
            // The shorter check timeout should not limit a full application download.
            update.timeout = Some(Duration::from_secs(15 * 60));
            change(app, |inner| {
                inner.view.phase = Phase::Available;
                inner.view.version = Some(update.version.clone());
                inner.view.notes = update.body.clone();
                inner.update = Some(update);
            });
            if !manual {
                let _ = download(app.clone(), true).await;
            }
        }
        Ok(None) => change(app, |inner| inner.view.phase = Phase::Current),
        Err(error) => fail(app, "check", error.to_string()),
    }
}

fn fail(app: &tauri::AppHandle, retry: &'static str, error: String) {
    change(app, |inner| {
        inner.view.phase = Phase::Error;
        inner.view.error = Some(error);
        inner.view.retry = retry;
        inner.cancel = None;
    });
}

#[tauri::command]
pub async fn download_app_update(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    ensure_window(&window, true)?;
    let state = app.state::<UpdaterState>();
    let _operation = state
        .operation
        .try_lock()
        .map_err(|_| "An update operation is in progress")?;
    download(app.clone(), false).await
}

// Both callers hold the operation lock through verification.
async fn download(app: tauri::AppHandle, background: bool) -> Result<(), String> {
    let state = app.state::<UpdaterState>();
    let (cancel, cancelled) = oneshot::channel();
    let update = {
        let mut inner = state.inner.lock();
        if inner.quitting || (background && !inner.view.auto_update) {
            return Ok(());
        }
        if inner.view.phase != Phase::Available
            && !(inner.view.phase == Phase::Error && inner.view.retry == "download")
        {
            return Err("No update is available to download".into());
        }
        let update = inner.update.clone().ok_or("No update candidate")?;
        inner.background_download = background;
        inner.view.phase = Phase::Downloading;
        inner.view.downloaded = 0;
        inner.view.total = None;
        inner.view.error = None;
        inner.view.retry = "download";
        inner.bytes = None;
        inner.cancel = Some(cancel);
        inner.view.revision += 1;
        emit(&app, &inner.view);
        update
    };
    let mut last_progress = Instant::now();
    let download = update.download(
        |chunk, total| {
            let mut inner = state.inner.lock();
            inner.view.downloaded += chunk as u64;
            inner.view.total = total.filter(|total| *total > 0);
            // Limit UI events without losing the final byte count.
            if last_progress.elapsed() >= Duration::from_millis(100) {
                inner.view.revision += 1;
                emit(&app, &inner.view);
                last_progress = Instant::now();
            }
        },
        || change(&app, |inner| inner.view.phase = Phase::Verifying),
    );
    tokio::select! {
        biased;
        _ = cancelled => change(&app, |inner| {
            inner.cancel = None;
            inner.view.phase = Phase::Available;
            inner.view.downloaded = 0;
            inner.view.total = None;
        }),
        result = download => match result {
            Ok(bytes) => change(&app, |inner| {
                // The plugin verifies the signature before returning these bytes.
                if inner.cancel.take().is_none() || (background && !inner.view.auto_update) {
                    inner.view.phase = Phase::Available;
                    return;
                }
                inner.bytes = Some(Arc::new(bytes));
                inner.view.phase = Phase::Ready;
            }),
            Err(error) => fail(&app, "download", error.to_string()),
        }
    }
    Ok(())
}

#[tauri::command]
pub fn cancel_app_update(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    ensure_window(&window, true)?;
    if let Some(cancel) = app.state::<UpdaterState>().inner.lock().cancel.take() {
        let _ = cancel.send(());
    }
    Ok(())
}

#[tauri::command]
pub async fn install_app_update(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    ensure_window(&window, true)?;
    let state = app.state::<UpdaterState>();
    let _operation = state
        .operation
        .try_lock()
        .map_err(|_| "An update operation is in progress")?;
    let (update, bytes) = {
        let mut inner = state.inner.lock();
        if inner.quitting {
            return Err("Application is quitting".into());
        }
        if inner.view.phase != Phase::Ready
            && !(inner.view.phase == Phase::Error && inner.view.retry == "install")
        {
            return Err("The update is not ready to install".into());
        }
        let package = verified_package(&inner)?;
        inner.view.phase = Phase::Installing;
        inner.view.error = None;
        inner.view.revision += 1;
        emit(&app, &inner.view);
        package
    };
    match tauri::async_runtime::spawn_blocking(move || install(update, bytes, false)).await {
        Ok(Ok(())) => app.request_restart(),
        Ok(Err(error)) => fail(&app, "install", error),
        Err(error) => fail(&app, "install", error.to_string()),
    }
    Ok(())
}

fn verified_package(inner: &Inner) -> Result<(Update, Arc<Vec<u8>>), String> {
    Ok((
        inner.update.clone().ok_or("No update candidate")?,
        inner.bytes.clone().ok_or("No verified update package")?,
    ))
}

fn install(update: Update, bytes: Arc<Vec<u8>>, silent: bool) -> Result<(), String> {
    use std::os::unix::ffi::OsStrExt;
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let bundle = executable
        .ancestors()
        .nth(3)
        .filter(|path| path.extension().is_some_and(|ext| ext == "app"))
        .ok_or("Open the installed Beluga.app before installing an update")?;
    if silent {
        // Avoid starting the plugin's interactive administrator fallback on quit.
        for path in [
            bundle,
            bundle.parent().ok_or("Missing installation directory")?,
        ] {
            let path =
                std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
            // SAFETY: path is a valid NUL-terminated string for the duration of access.
            if unsafe { libc::access(path.as_ptr(), libc::W_OK | libc::X_OK) } != 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
    }
    update
        .install(bytes.as_slice())
        .map_err(|error| error.to_string())
}

fn failure_marker() -> std::path::PathBuf {
    crate::app::data_dir().join("update-install-failed")
}

// AppKit's terminate: can skip ExitRequested. Both it and app.exit() reach Exit.
// Only use bytes already verified in memory. There is no event loop after this callback.
pub fn on_quit(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<UpdaterState>() else {
        return;
    };
    let package = {
        let mut inner = state.inner.lock();
        inner.quitting = true;
        if !inner.view.auto_update || inner.view.phase != Phase::Ready {
            return;
        }
        let Ok(package) = verified_package(&inner) else {
            return;
        };
        inner.view.phase = Phase::Installing;
        package
    };
    if let Err(error) = install(package.0, package.1, true) {
        eprintln!("Beluga automatic update: {error}");
        let _ = std::fs::write(failure_marker(), app.package_info().version.to_string());
    }
}

#[tauri::command]
pub fn close_update_panel(window: tauri::WebviewWindow) -> Result<(), String> {
    ensure_window(&window, true)?;
    window.hide().map_err(|error| error.to_string())
}

pub fn setup(app: &tauri::AppHandle) -> tauri::Result<()> {
    let failed = std::fs::read_to_string(failure_marker())
        .ok()
        .is_some_and(|version| version == app.package_info().version.to_string());
    let _ = std::fs::remove_file(failure_marker());
    app.manage(UpdaterState {
        operation: AsyncMutex::new(()),
        inner: Mutex::new(Inner {
            view: Snapshot {
                revision: 0,
                phase: if failed { Phase::Error } else { Phase::Idle },
                current_version: app.package_info().version.to_string(),
                version: None,
                notes: None,
                downloaded: 0,
                total: None,
                auto_update: crate::app::auto_update(app),
                error: failed.then(|| "Automatic installation failed on the last quit".into()),
                retry: "check",
            },
            update: None,
            bytes: None,
            cancel: None,
            background_download: false,
            quitting: false,
        }),
    });
    tauri::WebviewWindowBuilder::new(
        app,
        LABEL,
        tauri::WebviewUrl::App("index.html?updater=1".into()),
    )
    .title("Beluga")
    .title_bar_style(tauri::TitleBarStyle::Overlay)
    .hidden_title(true)
    .inner_size(400., 168.)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .center()
    .visible(false)
    .build()?;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        if failed {
            tokio::time::sleep(Duration::from_secs(24 * 60 * 60)).await;
        }
        loop {
            check(&handle, false).await;
            tokio::time::sleep(Duration::from_secs(24 * 60 * 60)).await;
        }
    });
    Ok(())
}
