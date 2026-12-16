use serde_json::Value;
use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem as Item, Submenu};

pub fn supported(language: &str) -> bool {
    matches!(
        language,
        "en" | "zh-CN" | "zh-TW" | "ja" | "ko" | "fr" | "de" | "es" | "pt" | "ru"
    )
}

pub(crate) fn catalog(language: &str) -> Result<Value, String> {
    let source = match language {
        "en" => include_str!("../../src/locales/en.json"),
        "zh-CN" => include_str!("../../src/locales/zh-CN.json"),
        "zh-TW" => include_str!("../../src/locales/zh-TW.json"),
        "ja" => include_str!("../../src/locales/ja.json"),
        "ko" => include_str!("../../src/locales/ko.json"),
        "fr" => include_str!("../../src/locales/fr.json"),
        "de" => include_str!("../../src/locales/de.json"),
        "es" => include_str!("../../src/locales/es.json"),
        "pt" => include_str!("../../src/locales/pt.json"),
        "ru" => include_str!("../../src/locales/ru.json"),
        _ => return Err("Unsupported application language".into()),
    };
    serde_json::from_str(source).map_err(|e| e.to_string())
}

pub fn sync_menu(app: &tauri::AppHandle, language: &str) -> Result<(), String> {
    let catalog = catalog(language)?;
    let fallback: Value = serde_json::from_str(include_str!("../../src/locales/en.json"))
        .map_err(|e| e.to_string())?;
    let text = |key: &str| {
        catalog[key]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| fallback[key].as_str())
    };
    // Keep the same predefined actions and shortcuts as Tauri's default menu.
    let build = || -> tauri::Result<()> {
        let application = Submenu::with_items(
            app,
            "Beluga",
            true,
            &[
                &Item::about(
                    app,
                    text("menuAbout"),
                    Some(AboutMetadata {
                        name: Some("Beluga".into()),
                        version: Some(app.package_info().version.to_string()),
                        ..Default::default()
                    }),
                )?,
                &Item::separator(app)?,
                &Item::services(app, text("menuServices"))?,
                &Item::separator(app)?,
                &Item::hide(app, text("menuHide"))?,
                &Item::hide_others(app, text("menuHideOthers"))?,
                &Item::separator(app)?,
                &Item::quit(app, text("menuQuit"))?,
            ],
        )?;
        let file = Submenu::with_items(
            app,
            text("menuFile").unwrap_or("File"),
            true,
            &[&Item::close_window(app, text("menuClose"))?],
        )?;
        let edit = Submenu::with_items(
            app,
            text("menuEdit").unwrap_or("Edit"),
            true,
            &[
                &Item::undo(app, text("menuUndo"))?,
                &Item::redo(app, text("menuRedo"))?,
                &Item::separator(app)?,
                &Item::cut(app, text("menuCut"))?,
                &Item::copy(app, text("menuCopy"))?,
                &Item::paste(app, text("menuPaste"))?,
                &Item::select_all(app, text("menuSelectAll"))?,
            ],
        )?;
        let view = Submenu::with_items(
            app,
            text("menuView").unwrap_or("View"),
            true,
            &[&Item::fullscreen(app, text("menuFullscreen"))?],
        )?;
        let window = Submenu::with_id_and_items(
            app,
            tauri::menu::WINDOW_SUBMENU_ID,
            text("menuWindow").unwrap_or("Window"),
            true,
            &[
                &Item::minimize(app, text("menuMinimize"))?,
                &Item::maximize(app, text("menuMaximize"))?,
                &Item::separator(app)?,
                &Item::close_window(app, text("menuClose"))?,
            ],
        )?;
        let help = Submenu::with_id_and_items(
            app,
            tauri::menu::HELP_SUBMENU_ID,
            text("menuHelp").unwrap_or("Help"),
            true,
            &[],
        )?;
        app.set_menu(Menu::with_items(
            app,
            &[&application, &file, &edit, &view, &window, &help],
        )?)?;
        Ok(())
    };
    build().map_err(|e| e.to_string())
}
