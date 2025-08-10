#[cfg(target_os = "macos")]
mod macos {
    use core_foundation::base::kCFAllocatorDefault;
    use core_foundation::mach_port::CFMachPortCreateRunLoopSource;
    use core_foundation::mach_port::CFMachPortRef;
    use core_foundation::runloop::{
        kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFRunLoopAddSource, CFRunLoopGetCurrent,
        CFRunLoopRunInMode,
    };
    use std::os::raw::{c_int, c_void};
    use std::ptr;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    use std::thread::{self, JoinHandle};
    use core_graphics::geometry::{CGPoint, CGRect};

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            eventsOfInterest: u64,
            callback: extern "C" fn(
                proxy: *mut c_void,
                etype: u32,
                event: *mut c_void,
                user_info: *mut c_void,
            ) -> *mut c_void,
            userInfo: *mut c_void,
        ) -> CFMachPortRef;
        fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    // Keyboard helpers
    fn CGEventGetIntegerValueField(event: *mut c_void, field: i32) -> i64;
    fn CGEventGetFlags(event: *mut c_void) -> u64;
        fn CGDisplayHideCursor(display: u32) -> c_int;
        fn CGDisplayShowCursor(display: u32) -> c_int;
    fn CGCursorIsVisible() -> u8;
        fn CGMainDisplayID() -> u32;
    fn CGWarpMouseCursorPosition(point: CGPoint);
    fn CGDisplayMoveCursorToPoint(display: u32, point: CGPoint);
    fn CGDisplayBounds(display: u32) -> CGRect;
    }

    const KCG_HID_EVENT_TAP: u32 = 0;
    const KCG_HEAD_INSERT_EVENT_TAP: u32 = 0;
    const KCG_EVENT_TAP_OPTION_DEFAULT: u32 = 0;

    const KCG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
    const KCG_EVENT_LEFT_MOUSE_UP: u32 = 2;
    const KCG_EVENT_RIGHT_MOUSE_DOWN: u32 = 3;
    const KCG_EVENT_RIGHT_MOUSE_UP: u32 = 4;
    const KCG_EVENT_MOUSE_MOVED: u32 = 5;
    const KCG_EVENT_LEFT_MOUSE_DRAGGED: u32 = 6;
    const KCG_EVENT_RIGHT_MOUSE_DRAGGED: u32 = 7;
    const KCG_EVENT_SCROLL_WHEEL: u32 = 22;
    const KCG_EVENT_OTHER_MOUSE_DOWN: u32 = 25;
    const KCG_EVENT_OTHER_MOUSE_UP: u32 = 26;
    const KCG_EVENT_OTHER_MOUSE_DRAGGED: u32 = 27;
    const KCG_EVENT_KEY_DOWN: u32 = 10;
    const KCG_EVENT_KEY_UP: u32 = 11;
    const KCG_EVENT_SYSTEM_DEFINED: u32 = 14;

    // (no keyboard constants needed)

    fn mask_for(types: &[u32]) -> u64 {
        let mut m: u64 = 0;
        for &t in types {
            m |= 1u64 << t;
        }
        m
    }

    fn super_hide_cursor() {
        // Try multiple times to ensure it stays hidden, in case another app shows it
        for _ in 0..8 {
            unsafe {
                CGDisplayHideCursor(CGMainDisplayID());
                if CGCursorIsVisible() == 0 { break; }
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
    }

    fn move_cursor_to_bottom_right() {
        unsafe {
            let d = CGMainDisplayID();
            let b = CGDisplayBounds(d);
            let mut x = b.origin.x + b.size.width - 2.0;
            let mut y = b.origin.y + b.size.height - 2.0;
            if !x.is_finite() || !y.is_finite() {
                x = 0.0;
                y = 0.0;
            }
            let p = CGPoint { x, y };
            CGDisplayMoveCursorToPoint(d, p);
            CGWarpMouseCursorPosition(p);
        }
    }

    extern "C" fn tap_callback(
        _proxy: *mut c_void,
        etype: u32,
        event: *mut c_void,
        _user_info: *mut c_void,
    ) -> *mut c_void {
        {
            // Block all mouse events and keep cursor frozen at bottom-right
            if etype == KCG_EVENT_MOUSE_MOVED
                || etype == KCG_EVENT_LEFT_MOUSE_DRAGGED
                || etype == KCG_EVENT_RIGHT_MOUSE_DRAGGED
                || etype == KCG_EVENT_SCROLL_WHEEL
                || etype == KCG_EVENT_OTHER_MOUSE_DRAGGED
                || etype == KCG_EVENT_LEFT_MOUSE_DOWN
                || etype == KCG_EVENT_LEFT_MOUSE_UP
                || etype == KCG_EVENT_RIGHT_MOUSE_DOWN
                || etype == KCG_EVENT_RIGHT_MOUSE_UP
                || etype == KCG_EVENT_OTHER_MOUSE_DOWN
                || etype == KCG_EVENT_OTHER_MOUSE_UP
            {
                // Immediately warp on mouse events to keep pointer frozen
                move_cursor_to_bottom_right();
                return ptr::null_mut();
            }
            // Allow only Ctrl+X and Ctrl+R; block other keys
            if etype == KCG_EVENT_KEY_DOWN || etype == KCG_EVENT_KEY_UP {
                let flags = unsafe { CGEventGetFlags(event) };
                let keycode = unsafe { CGEventGetIntegerValueField(event, 9) }; // kCGKeyboardEventKeycode
                let is_ctrl = (flags & 0x0004_0000) != 0; // kCGEventFlagMaskControl
                let is_x = keycode == 7;  // 'X' key on US keyboard layout
                let is_r = keycode == 15; // 'R' key on US keyboard layout
                if is_ctrl && (is_x || is_r) {
                    return event; // allow
                } else {
                    return ptr::null_mut(); // block
                }
            }
            // Block media/FN keys
            if etype == KCG_EVENT_SYSTEM_DEFINED {
                return ptr::null_mut();
            }
            // Pass through non-mouse events (keyboard etc.) so Ctrl+X works
            event
        }
    }

    pub struct MouseBlocker {
        shutdown: Arc<AtomicBool>,
        handle: Option<JoinHandle<()>>,
    }

    impl MouseBlocker {
        pub fn new() -> Result<Self, String> {
            // Robust hide
            super_hide_cursor();

            let shutdown = Arc::new(AtomicBool::new(false));
            let shutdown_flag = shutdown.clone();

            let handle = thread::Builder::new()
                .name("mouse-blocker".into())
                .spawn(move || unsafe {
                    let mask = mask_for(&[
                        KCG_EVENT_LEFT_MOUSE_DOWN,
                        KCG_EVENT_LEFT_MOUSE_UP,
                        KCG_EVENT_RIGHT_MOUSE_DOWN,
                        KCG_EVENT_RIGHT_MOUSE_UP,
                        KCG_EVENT_MOUSE_MOVED,
                        KCG_EVENT_LEFT_MOUSE_DRAGGED,
                        KCG_EVENT_RIGHT_MOUSE_DRAGGED,
                        KCG_EVENT_SCROLL_WHEEL,
                        KCG_EVENT_OTHER_MOUSE_DOWN,
                        KCG_EVENT_OTHER_MOUSE_UP,
                        KCG_EVENT_OTHER_MOUSE_DRAGGED,
                        KCG_EVENT_KEY_DOWN,
                        KCG_EVENT_KEY_UP,
                        KCG_EVENT_SYSTEM_DEFINED,
                    ]);

                    let tap = CGEventTapCreate(
                        KCG_HID_EVENT_TAP,
                        KCG_HEAD_INSERT_EVENT_TAP,
                        KCG_EVENT_TAP_OPTION_DEFAULT,
                        mask,
                        tap_callback,
                        ptr::null_mut(),
                    );
                    if tap.is_null() {
                        return;
                    }

                    let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0);
                    let rl = CFRunLoopGetCurrent();
                    CFRunLoopAddSource(rl, source, kCFRunLoopCommonModes);

                    CGEventTapEnable(tap, true);

                    super_hide_cursor();
                    // Move to bottom-right once initially
                    {
                        // inline helper: compute bottom-right and warp
                        let d = CGMainDisplayID();
                        let b = CGDisplayBounds(d);
                        let mut x = b.origin.x + b.size.width - 2.0;
                        let mut y = b.origin.y + b.size.height - 2.0;
                        if !x.is_finite() || !y.is_finite() { x = 0.0; y = 0.0; }
                        let p = CGPoint { x, y };
                        CGDisplayMoveCursorToPoint(d, p);
                        CGWarpMouseCursorPosition(p);
                    }

                    if let Ok(term) = std::env::var("TERM_PROGRAM") {
                        let target = if term.eq_ignore_ascii_case("Apple_Terminal") {
                            "Terminal"
                        } else if term.to_lowercase().contains("iterm") {
                            "iTerm"
                        } else if term.to_lowercase().contains("vscode")
                            || term.to_lowercase().contains("code")
                        {
                            "Code"
                        } else {
                            "Terminal"
                        };
                                // Use robust hide to ensure cursor is hidden
            super_hide_cursor();
                        let script = format!("tell application \"{}\" to activate", target);
                        let _ = std::process::Command::new("osascript")
                            .arg("-e")
                            .arg(script)
                            .status();
                    }

                    let mut ticks: u32 = 0;
                    while !shutdown_flag.load(Ordering::Relaxed) {
                        // Tight loop to keep cursor pinned
                        CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.01, 0u8);
                        ticks = ticks.wrapping_add(1);
                        // Re-hide and re-warp every tick
                        super_hide_cursor();
                        move_cursor_to_bottom_right();
                    }

                    CGEventTapEnable(tap, false);
                })
                .map_err(|e| {
                    unsafe {
                        let _ = CGDisplayShowCursor(CGMainDisplayID());
                    }
                    e.to_string()
                })?;

            Ok(Self {
                shutdown,
                handle: Some(handle),
            })
        }
    }

    impl Drop for MouseBlocker {
        fn drop(&mut self) {
            if let Some(handle) = self.handle.take() {
                self.shutdown.store(true, Ordering::Relaxed);
                let _ = handle.join();
            }
            unsafe {
                let _ = CGDisplayShowCursor(CGMainDisplayID());
            }
        }
    }

    pub fn create_mouse_blocker() -> Result<MouseBlocker, String> {
        MouseBlocker::new()
    }
}

#[cfg(not(target_os = "macos"))]
mod macos {
    pub struct MouseBlocker;
    impl MouseBlocker {
        pub fn new() -> Result<Self, String> {
            Ok(Self)
        }
    }
    pub fn create_mouse_blocker() -> Result<MouseBlocker, String> {
        MouseBlocker::new()
    }
}

pub use macos::create_mouse_blocker;
