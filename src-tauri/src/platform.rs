use crate::{geometry::Rect, integrations::Terminal};
use std::{
    ffi::{c_void, CString},
    ptr,
};
type CF = *const c_void;
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Size {
    width: f64,
    height: f64,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct CGRect {
    origin: Point,
    size: Size,
}
#[repr(C)]
#[derive(Default)]
struct Range {
    location: isize,
    length: isize,
}
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXUIElementSetMessagingTimeout(element: CF, timeout: f32) -> i32;
    fn AXUIElementCreateSystemWide() -> CF;
    fn AXUIElementCreateApplication(pid: i32) -> CF;
    fn AXUIElementCopyAttributeValue(element: CF, name: CF, value: *mut CF) -> i32;
    fn AXUIElementCopyParameterizedAttributeValue(
        element: CF,
        name: CF,
        parameter: CF,
        value: *mut CF,
    ) -> i32;
    fn AXValueGetValue(value: CF, kind: u32, result: *mut c_void) -> bool;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CF;
    fn AXUIElementGetPid(element: CF, pid: *mut i32) -> i32;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(allocator: CF, string: *const i8, encoding: u32) -> CF;
    fn CFRelease(value: CF);
    fn CFEqual(a: CF, b: CF) -> bool;
    fn CFArrayGetCount(value: CF) -> isize;
    fn CFArrayGetValueAtIndex(value: CF, index: isize) -> CF;
    fn CFDictionaryGetValue(value: CF, key: CF) -> CF;
    fn CFNumberGetValue(value: CF, kind: i32, result: *mut c_void) -> bool;
}
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(options: u32, relative: u32) -> CF;
    fn CGRectMakeWithDictionaryRepresentation(value: CF, result: *mut CGRect) -> bool;
}
unsafe extern "C" {
    fn proc_pidpath(pid: i32, buffer: *mut c_void, size: u32) -> i32;
}
struct Owned(CF);
impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}
fn string(value: &str) -> Owned {
    let value = CString::new(value).expect("static CFString");
    Owned(unsafe { CFStringCreateWithCString(ptr::null(), value.as_ptr(), 0x08000100) })
}
fn attribute(element: CF, name: &str) -> Option<Owned> {
    // A stalled or permission-revoked accessibility target must not hold this worker indefinitely.
    if unsafe { AXUIElementSetMessagingTimeout(element, 0.05) } != 0 { return None; }
    let mut result = ptr::null();
    let status = unsafe { AXUIElementCopyAttributeValue(element, string(name).0, &mut result) };
    (status == 0 && !result.is_null()).then_some(Owned(result))
}
pub fn file_icon(path: &str) -> Option<Vec<u8>> {
    use objc2::{class, msg_send, rc::Retained, runtime::AnyObject};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    use std::{
        collections::HashMap,
        sync::OnceLock,
        time::{Duration, Instant},
    };
    static CACHE: OnceLock<parking_lot::Mutex<HashMap<String, (Instant, Vec<u8>)>>> =
        OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut cache = cache.lock();
    if let Some((created, bytes)) = cache.get(path) {
        if created.elapsed() < Duration::from_secs(300) {
            return Some(bytes.clone());
        }
    }
    let bytes = objc2::rc::autoreleasepool(|_| unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let path = NSString::from_str(path);
        let image: *mut AnyObject = msg_send![workspace, iconForFile: &*path];
        if image.is_null() {
            return None;
        }
        let bitmap: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
        let bitmap: *mut AnyObject = msg_send![bitmap,
            initWithBitmapDataPlanes:ptr::null_mut::<*mut u8>(),
            pixelsWide:64isize, pixelsHigh:64isize, bitsPerSample:8isize,
            samplesPerPixel:4isize, hasAlpha:true, isPlanar:false,
            colorSpaceName:&*NSString::from_str("NSDeviceRGBColorSpace"),
            bytesPerRow:0isize, bitsPerPixel:0isize];
        let bitmap = Retained::<AnyObject>::from_raw(bitmap)?;
        let context: *mut AnyObject =
            msg_send![class!(NSGraphicsContext), graphicsContextWithBitmapImageRep:&*bitmap];
        if context.is_null() {
            return None;
        }
        let _: () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
        let _: () = msg_send![class!(NSGraphicsContext), setCurrentContext:context];
        let _: () = msg_send![image,
            drawInRect:NSRect::new(NSPoint::new(0., 0.), NSSize::new(64., 64.)),
            fromRect:NSRect::new(NSPoint::new(0., 0.), NSSize::new(0., 0.)),
            operation:2usize, fraction:1.0f64];
        let _: () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
        let properties: *mut AnyObject = msg_send![class!(NSDictionary), dictionary];
        let png: *mut AnyObject =
            msg_send![&*bitmap, representationUsingType: 4usize, properties: properties];
        if png.is_null() {
            return None;
        }
        let length: usize = msg_send![png, length];
        let bytes: *const u8 = msg_send![png, bytes];
        if bytes.is_null() || length > 16_000_000 {
            return None;
        }
        Some(std::slice::from_raw_parts(bytes, length).to_vec())
    })?;
    if cache.len() >= 128 {
        cache.clear();
    }
    cache.insert(path.to_string(), (Instant::now(), bytes.clone()));
    Some(bytes)
}

// 只读取系统设置窗口的 PID、层级和边界；不读取窗口标题或屏幕内容。
pub fn system_settings_bounds() -> Option<Rect> {
    let windows = Owned(unsafe { CGWindowListCopyWindowInfo(17, 0) });
    if windows.0.is_null() {
        return None;
    }
    let owner = string("kCGWindowOwnerPID");
    let layer_key = string("kCGWindowLayer");
    let bounds_key = string("kCGWindowBounds");
    let mut best: Option<Rect> = None;
    for index in 0..unsafe { CFArrayGetCount(windows.0) } {
        let entry = unsafe { CFArrayGetValueAtIndex(windows.0, index) };
        let pid_value = unsafe { CFDictionaryGetValue(entry, owner.0) };
        let layer_value = unsafe { CFDictionaryGetValue(entry, layer_key.0) };
        if pid_value.is_null() || layer_value.is_null() {
            continue;
        }
        let (mut pid, mut layer) = (0i32, 0i32);
        if !unsafe { CFNumberGetValue(pid_value, 3, (&mut pid as *mut i32).cast()) }
            || !unsafe { CFNumberGetValue(layer_value, 3, (&mut layer as *mut i32).cast()) }
            || layer != 0
        {
            continue;
        }
        let mut path = [0u8; 4096];
        let count = unsafe { proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
        if count <= 0 {
            continue;
        }
        let path = String::from_utf8_lossy(&path[..count as usize]);
        if !path.starts_with("/System/Applications/System Settings.app/") {
            continue;
        }
        let bounds = unsafe { CFDictionaryGetValue(entry, bounds_key.0) };
        let mut rect = CGRect::default();
        if bounds.is_null()
            || !unsafe { CGRectMakeWithDictionaryRepresentation(bounds, &mut rect) }
            || rect.size.width < 300.
            || rect.size.height < 300.
        {
            continue;
        }
        let rect = Rect {
            x: rect.origin.x,
            y: rect.origin.y,
            width: rect.size.width,
            height: rect.size.height,
        };
        if best.is_none_or(|old| rect.width * rect.height > old.width * old.height) {
            best = Some(rect);
        }
    }
    best
}

pub fn left_mouse_button_down() -> bool {
    use objc2::{class, msg_send};
    let buttons: usize = unsafe { msg_send![class!(NSEvent), pressedMouseButtons] };
    buttons & 1 != 0
}

pub fn application_drag_icon(path: &str) -> Option<Vec<u8>> {
    use objc2::{class, msg_send, rc::Retained, runtime::AnyObject};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    objc2::rc::autoreleasepool(|_| unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let name = NSString::from_str(path);
        let icon: *mut AnyObject = msg_send![workspace, iconForFile:&*name];
        if icon.is_null() {
            return None;
        }
        let canvas: *mut AnyObject = msg_send![class!(NSImage), alloc];
        let canvas: *mut AnyObject = msg_send![canvas, initWithSize:NSSize::new(64.,64.)];
        let canvas = Retained::<AnyObject>::from_raw(canvas)?;
        let _: () = msg_send![&*canvas, lockFocus];
        let _: () = msg_send![icon, drawInRect:NSRect::new(NSPoint::new(0.,0.),NSSize::new(64.,64.)), fromRect:NSRect::new(NSPoint::new(0.,0.),NSSize::new(0.,0.)), operation:2usize, fraction:1.0f64];
        let _: () = msg_send![&*canvas, unlockFocus];
        let tiff: *mut AnyObject = msg_send![&*canvas, TIFFRepresentation];
        if tiff.is_null() {
            return None;
        }
        let bitmap: *mut AnyObject = msg_send![class!(NSBitmapImageRep), imageRepWithData:tiff];
        if bitmap.is_null() {
            return None;
        }
        let properties: *mut AnyObject = msg_send![class!(NSDictionary), dictionary];
        let png: *mut AnyObject =
            msg_send![bitmap, representationUsingType:4usize, properties:properties];
        if png.is_null() {
            return None;
        }
        let length: usize = msg_send![png, length];
        let bytes: *const u8 = msg_send![png, bytes];
        if bytes.is_null() || length > 1_000_000 {
            return None;
        }
        Some(std::slice::from_raw_parts(bytes, length).to_vec())
    })
}

pub fn trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}
pub fn application_path(bundle: &str) -> Option<std::path::PathBuf> {
    use objc2::{class, msg_send, runtime::AnyObject};
    use objc2_foundation::NSString;
    objc2::rc::autoreleasepool(|_| unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let id = NSString::from_str(bundle);
        let url: *mut AnyObject = msg_send![workspace, URLForApplicationWithBundleIdentifier: &*id];
        if url.is_null() {
            return None;
        }
        let path: *const NSString = msg_send![url, path];
        (!path.is_null()).then(|| std::path::PathBuf::from((*path).to_string()))
    })
}

fn frontmost_terminal() -> Option<(Terminal, i32)> {
    use objc2::{class, msg_send, runtime::AnyObject};
    use objc2_foundation::NSString;
    objc2::rc::autoreleasepool(|_| unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let app: *mut AnyObject = msg_send![workspace, frontmostApplication];
        if app.is_null() {
            return None;
        }
        let bundle: *const NSString = msg_send![app, bundleIdentifier];
        if bundle.is_null() {
            return None;
        }
        let bundle = (*bundle).to_string();
        let terminal = Terminal::ALL.into_iter().find(|t| t.bundle() == bundle)?;
        let pid: i32 = msg_send![app, processIdentifier];
        Some((terminal, pid))
    })
}

pub fn focused_terminal_program() -> Option<&'static str> {
    frontmost_terminal().map(|(terminal, _)| terminal.program())
}

pub fn caret() -> Option<Rect> {
    caret_for(focused_terminal_program()?, None)
}

pub fn caret_for(program: &str, grid: Option<crate::terminal_model::CursorGrid>) -> Option<Rect> {
    if !trusted() {
        return None;
    }
    let terminal = Terminal::from_program(program)?;
    let (frontmost, frontmost_pid) = frontmost_terminal()?;
    if terminal != frontmost {
        return None;
    }
    // Rex and Kaku expose the focused terminal pane on their application AX element.
    let target = Owned(unsafe {
        match terminal {
            Terminal::Rex | Terminal::Kaku => AXUIElementCreateApplication(frontmost_pid),
            _ => AXUIElementCreateSystemWide(),
        }
    });
    let focused = attribute(target.0, "AXFocusedUIElement")?;
    if unsafe { AXUIElementSetMessagingTimeout(focused.0, 0.05) } != 0 { return None; }
    let mut pid = 0;
    if unsafe { AXUIElementGetPid(focused.0, &mut pid) } != 0 || pid != frontmost_pid {
        return None;
    }
    let mut path = [0u8; 4096];
    let count = unsafe { proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    if count <= 0 {
        return None;
    }
    let path = String::from_utf8_lossy(&path[..count as usize]);
    let bundle_path = application_path(terminal.bundle())?;
    if frontmost_terminal()? != (terminal, pid)
        || !std::path::Path::new(path.as_ref()).starts_with(bundle_path)
    {
        return None;
    }
    let role = attribute(focused.0, "AXRole")?;
    if !unsafe { CFEqual(role.0, string("AXTextArea").0) } {
        return None;
    }
    if let Some(selected) = attribute(focused.0, "AXSelectedTextRange") {
        let mut range = Range::default();
        if !unsafe { AXValueGetValue(selected.0, 4, (&mut range as *mut Range).cast()) }
            || range.length < 0
            || range.length > 1
        {
            return None;
        }
        // 文本选择属于主动隐藏条件，不能绕到网格后备定位。
        if let Some(rect) = range_caret(focused.0, range) {
            return Some(rect);
        }
    }
    let position = attribute(focused.0, "AXPosition")?;
    let size = attribute(focused.0, "AXSize")?;
    let mut origin = Point::default();
    let mut dimensions = Size::default();
    if !unsafe { AXValueGetValue(position.0, 1, (&mut origin as *mut Point).cast()) }
        || !unsafe { AXValueGetValue(size.0, 2, (&mut dimensions as *mut Size).cast()) }
    {
        return None;
    }
    crate::geometry::grid_caret(
        Rect {
            x: origin.x,
            y: origin.y,
            width: dimensions.width,
            height: dimensions.height,
        },
        grid?,
    )
}

fn range_caret(focused: CF, mut range: Range) -> Option<Rect> {
    if range.location < 0 || unsafe { AXUIElementSetMessagingTimeout(focused, 0.05) } != 0 {
        return None;
    }
    range.length = 1;
    let query = Owned(unsafe { AXValueCreate(4, (&range as *const Range).cast()) });
    let mut bounds = ptr::null();
    if unsafe {
        AXUIElementCopyParameterizedAttributeValue(
            focused,
            string("AXBoundsForRange").0,
            query.0,
            &mut bounds,
        )
    } != 0
        || bounds.is_null()
    {
        return None;
    }
    let bounds = Owned(bounds);
    let mut rect = CGRect::default();
    if !unsafe { AXValueGetValue(bounds.0, 3, (&mut rect as *mut CGRect).cast()) }
        || rect.size.height <= 0.
    {
        return None;
    }
    Some(Rect {
        x: rect.origin.x,
        y: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
    })
}
