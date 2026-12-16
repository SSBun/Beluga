use std::cell::RefCell;

use objc2::{
    define_class, msg_send, rc::Retained, runtime::{AnyClass, AnyObject}, sel, AnyThread, MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSAppearance, NSAppearanceCustomization, NSAppearanceNameVibrantDark, NSAutoresizingMaskOptions, NSBackingStoreType,
    NSColor, NSEventMask, NSImage, NSPanel, NSPopUpMenuWindowLevel, NSStatusBar, NSStatusItem,
    NSVariableStatusItemLength, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
    NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{ns_string, MainThreadMarker, NSData, NSObject, NSPoint, NSRect, NSSize};
use tauri::Emitter;

use super::{HEIGHT, LABEL, WIDTH};

thread_local! {
    static MENU: RefCell<Option<NativeMenu>> = const { RefCell::new(None) };
}

struct NativeMenu {
    app: tauri::AppHandle,
    item: Retained<NSStatusItem>,
    panel: Retained<MenuPanel>,
    // NSControl's target is weak, so keep the receiver alive with the menu.
    _target: Retained<MenuTarget>,
}

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "BelugaStatusPanel"]
    struct MenuPanel;

    impl MenuPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool { true }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool { false }

        #[unsafe(method(resignKeyWindow))]
        fn resign_key(&self) {
            unsafe { let _: () = msg_send![super(self), resignKeyWindow]; }
            self.orderOut(None);
        }

        #[unsafe(method(cancelOperation:))]
        fn cancel(&self, _sender: Option<&AnyObject>) { dismiss(self); }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "BelugaStatusMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(toggle:))]
        fn toggle(&self, _sender: Option<&AnyObject>) {
            let mtm = MainThreadMarker::from(self);
            let Some((app, item, panel)) = MENU.with_borrow(|menu| {
                menu.as_ref().map(|menu| (menu.app.clone(), menu.item.clone(), menu.panel.clone()))
            }) else { return };
            // AppKit activation may re-enter application callbacks; hold no RefCell borrow here.
            if panel.isVisible() { dismiss(&panel); return; }
            let Some(button) = item.button(mtm) else { return };
            let Some(anchor) = button.window() else { return };
            let Some(screen) = anchor.screen() else { return };
            let icon = anchor.convertRectToScreen(button.convertRect_toView(button.bounds(), None));
            let area = screen.visibleFrame();
            let x = icon.origin.x
                .clamp(area.origin.x, (area.origin.x + area.size.width - WIDTH).max(area.origin.x));
            let y = (icon.origin.y - HEIGHT)
                .clamp(area.origin.y, (area.origin.y + area.size.height - HEIGHT).max(area.origin.y));
            panel.setFrameOrigin(NSPoint::new(x, y));
            // Keep the current Space and application active until Settings is selected.
            panel.makeKeyAndOrderFront(None);
            let _ = app.emit_to(LABEL, "status-menu-opened", ());
        }
    }
);

/// Tauri retains the WKWebView and its IPC handlers; this main-thread bridge
/// only owns the native material, panel and menu bar item.
pub fn install(app: tauri::AppHandle, webview: &NSView, mtm: MainThreadMarker) {
    let bounds = NSRect::new(NSPoint::new(0., 0.), NSSize::new(WIDTH, HEIGHT));
    webview.removeFromSuperview();
    webview.setFrame(bounds);
    webview.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let surface: Retained<NSView> = if let Some(class) = AnyClass::get(c"NSGlassEffectView") {
        // Public macOS 26 API, checked at runtime so older deployments do not
        // link against a class that is unavailable on their OS.
        let allocated: objc2::rc::Allocated<NSView> = unsafe { msg_send![class, alloc] };
        let glass: Retained<NSView> = unsafe { msg_send![allocated, initWithFrame: bounds] };
        unsafe {
            let _: () = msg_send![&glass, setStyle: 1isize]; // NSGlassEffectViewStyleClear
            let _: () = msg_send![&glass, setCornerRadius: 12f64];
            let _: () = msg_send![&glass, setContentView: webview];
        }
        glass
    } else {
        let material = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), bounds);
        material.setMaterial(NSVisualEffectMaterial::Popover);
        material.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        material.setState(NSVisualEffectState::Active);
        material.setWantsLayer(true);
        if let Some(layer) = material.layer() {
            layer.setCornerRadius(12.);
            layer.setMasksToBounds(true);
        }
        material.addSubview(webview);
        material.into_super()
    };

    let panel: Retained<MenuPanel> = unsafe {
        msg_send![MenuPanel::alloc(mtm),
            initWithContentRect: bounds,
            styleMask: NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    panel.setTitle(ns_string!("Beluga"));
    panel.setContentView(Some(&surface));
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    panel.setLevel(NSPopUpMenuWindowLevel);
    panel.setBecomesKeyOnlyIfNeeded(false);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Transient,
    );
    // Prefer the modern appearance for Clear Glass; retain a compatible
    // appearance when running on a pre-Dark-Aqua deployment.
    let appearance = NSAppearance::appearanceNamed(ns_string!("NSAppearanceNameDarkAqua"))
        .or_else(|| NSAppearance::appearanceNamed(unsafe { NSAppearanceNameVibrantDark }));
    panel.setAppearance(appearance.as_deref());

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let button = item.button(mtm).expect("status item has a button");
    let data = NSData::with_bytes(include_bytes!("../../icons/menu-bar.png"));
    let image =
        NSImage::initWithData(NSImage::alloc(), &data).expect("valid menu bar template PNG");
    image.setTemplate(true);
    image.setSize(NSSize::new(18., 18.));
    button.setImage(Some(&image));
    button.setToolTip(Some(ns_string!("Beluga")));
    let target: Retained<MenuTarget> = unsafe { msg_send![MenuTarget::alloc(mtm), init] };
    unsafe {
        button.setTarget(Some(&target));
        button.setAction(Some(sel!(toggle:)));
    }
    button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
    MENU.with_borrow_mut(|menu| {
        *menu = Some(NativeMenu {
            app,
            item,
            panel,
            _target: target,
        })
    });
}

fn dismiss(panel: &MenuPanel) {
    panel.orderOut(None);
}

pub fn present_settings(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let mtm = MainThreadMarker::new().expect("settings presentation on main queue");
    // Tauri owns the NSWindow throughout this synchronous main-thread call.
    let native = unsafe { &*window.ns_window()?.cast::<objc2_app_kit::NSWindow>() };
    let previous = native.collectionBehavior();
    let move_here = !native.isOnActiveSpace()
        && !previous.contains(NSWindowCollectionBehavior::CanJoinAllSpaces);
    if move_here {
        native.setCollectionBehavior(previous | NSWindowCollectionBehavior::MoveToActiveSpace);
    }
    let app = NSApplication::sharedApplication(mtm);
    if app.isHidden() { app.unhide(None); }
    if native.isMiniaturized() { native.deminiaturize(None); }
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    native.makeKeyAndOrderFront(None);
    if move_here { native.setCollectionBehavior(previous); }
    Ok(())
}

pub fn hide() {
    let panel = MENU.with_borrow(|menu| menu.as_ref().map(|menu| menu.panel.clone()));
    if let Some(panel) = panel { dismiss(&panel); }
}

pub fn shutdown() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let menu = MENU.with_borrow_mut(|menu| menu.take());
    if let Some(menu) = menu {
        dismiss(&menu.panel);
        if let Some(button) = menu.item.button(mtm) {
            unsafe {
                button.setTarget(None);
                button.setAction(None);
            }
        }
        NSStatusBar::systemStatusBar().removeStatusItem(&menu.item);
    }
}
