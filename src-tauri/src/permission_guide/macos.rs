use objc2::{
    define_class, msg_send, rc::Retained, runtime::ProtocolObject, AnyThread, DefinedClass,
    MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession,
    NSDraggingSource, NSEvent, NSEventType, NSImage, NSView, NSWindow,
};
use objc2_foundation::{
    MainThreadMarker, NSData, NSMutableArray, NSObject, NSObjectProtocol, NSPoint, NSProcessInfo,
    NSRect, NSSize, NSString, NSURL,
};
use std::{cell::RefCell, path::PathBuf};

// Keep an explicit owner for the whole native session; never depend on a
// delegate parameter retaining the source after beginDraggingSession returns.
thread_local! {
    static ACTIVE_SOURCE: RefCell<Option<Retained<FileDragSource>>> = const { RefCell::new(None) };
}

struct FileDragState {
    completed: RefCell<Option<Box<dyn FnOnce() + Send>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "BelugaApplicationDragSource"]
    #[ivars = FileDragState]
    struct FileDragSource;

    unsafe impl NSObjectProtocol for FileDragSource {}

    unsafe impl NSDraggingSource for FileDragSource {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        unsafe fn allowed_operation(
            &self,
            _session: &NSDraggingSession,
            _context: NSDraggingContext,
        ) -> NSDragOperation {
            NSDragOperation::Copy
        }
        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        unsafe fn ended(
            &self,
            _session: &NSDraggingSession,
            _point: NSPoint,
            _operation: NSDragOperation,
        ) {
            let owner = ACTIVE_SOURCE.with_borrow_mut(|slot| {
                if slot
                    .as_ref()
                    .is_some_and(|source| std::ptr::eq(&**source, self))
                {
                    slot.take()
                } else {
                    None
                }
            });
            let callback = self.ivars().completed.borrow_mut().take();
            if let Some(callback) = callback {
                callback();
            }
            drop(owner);
        }
    }
);

impl FileDragSource {
    fn new(mtm: MainThreadMarker, completed: impl FnOnce() + Send + 'static) -> Retained<Self> {
        let object = Self::alloc(mtm).set_ivars(FileDragState {
            completed: RefCell::new(Some(Box::new(completed))),
        });
        unsafe { msg_send![super(object), init] }
    }
}

fn source_event(
    window: &tauri::WebviewWindow,
) -> Option<(MainThreadMarker, Retained<NSView>, Retained<NSEvent>)> {
    let mtm = MainThreadMarker::new()?;
    let raw = window.ns_window().ok()?;
    if raw.is_null() {
        return None;
    }
    let native = unsafe { &*raw.cast::<NSWindow>() };
    if !native.isVisible() {
        return None;
    }
    let event = NSApplication::sharedApplication(mtm).currentEvent()?;
    let age = NSProcessInfo::processInfo().systemUptime() - event.timestamp();
    if !matches!(
        event.r#type(),
        NSEventType::LeftMouseDown | NSEventType::LeftMouseDragged
    ) || event.windowNumber() != native.windowNumber()
        || !(0.0..=0.25).contains(&age)
        || !crate::platform::left_mouse_button_down()
    {
        return None;
    }
    Some((mtm, native.contentView()?, event))
}

pub fn current_drag_event(window: &tauri::WebviewWindow) -> bool {
    source_event(window).is_some()
}

pub fn start_drag(
    window: &tauri::WebviewWindow,
    bundle: PathBuf,
    icon: Vec<u8>,
    completed: impl FnOnce() + Send + 'static,
) -> Result<(), String> {
    let (mtm, view, event) =
        source_event(window).ok_or("A recent mouse drag in this window is required")?;
    if ACTIVE_SOURCE.with_borrow(|source| source.is_some()) {
        return Err("A native drag session is already active".into());
    }
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&icon))
        .ok_or("Unable to load the drag icon")?;
    let point = view.convertPoint_fromView(event.locationInWindow(), None);
    let size = NSSize::new(64., 64.);
    let url =
        NSURL::fileURLWithPath_isDirectory(&NSString::from_str(&bundle.to_string_lossy()), true);
    let item = NSDraggingItem::initWithPasteboardWriter(
        NSDraggingItem::alloc(),
        &ProtocolObject::from_retained(url),
    );
    unsafe {
        item.setDraggingFrame_contents(
            NSRect::new(NSPoint::new(point.x - 32., point.y - 32.), size),
            Some(&*image),
        );
    }
    let items = NSMutableArray::<NSDraggingItem>::new();
    items.addObject(&*item);
    let source = FileDragSource::new(mtm, completed);
    ACTIVE_SOURCE.with_borrow_mut(|slot| *slot = Some(source.clone()));
    // Use the actual event. The documented API can return nil on failure even
    // though the SDK's generated declaration is nonnull; handle it explicitly.
    let session: Option<Retained<NSDraggingSession>> = unsafe {
        msg_send![&*view, beginDraggingSessionWithItems: &*items, event: &*event,
            source: ProtocolObject::<dyn NSDraggingSource>::from_ref(&*source)]
    };
    if session.is_none() {
        ACTIVE_SOURCE.with_borrow_mut(|slot| {
            if slot
                .as_ref()
                .is_some_and(|current| std::ptr::eq(&**current, &*source))
            {
                slot.take();
            }
        });
        return Err("AppKit could not start the drag session".into());
    }
    Ok(())
}
