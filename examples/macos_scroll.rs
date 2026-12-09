//! Scroll over the window, press Option+Enter, scroll again, then return to
//! windowed mode and scroll once more. Compare the deltas in the terminal.

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This example requires macOS.");
}

#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use minifb::{Key, KeyRepeat, ScaleMode, Window, WindowOptions};
    use std::ffi::{c_char, c_void, CStr};
    use std::mem;

    const WIDTH: usize = 640;
    const HEIGHT: usize = 360;

    type Object = *mut c_void;
    type Selector = *const c_void;

    #[cfg(target_arch = "aarch64")]
    type Bool = bool;
    #[cfg(target_arch = "x86_64")]
    type Bool = i8;
    #[cfg(target_arch = "aarch64")]
    const DISPLAY: Bool = true;
    #[cfg(target_arch = "x86_64")]
    const DISPLAY: Bool = 1;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        origin: [f64; 2],
        size: [f64; 2],
    }

    struct Windowed {
        frame: Rect,
        style: usize,
    }

    #[link(name = "objc")]
    extern "C" {
        fn objc_msgSend();
        fn sel_registerName(name: *const c_char) -> Selector;
        #[cfg(target_arch = "x86_64")]
        fn objc_msgSend_stret(result: *mut Rect, receiver: Object, selector: Selector);
    }

    fn selector(name: &[u8]) -> Selector {
        let name = CStr::from_bytes_with_nul(name).unwrap();
        unsafe { sel_registerName(name.as_ptr()) }
    }

    unsafe fn frame(receiver: Object) -> Rect {
        let frame = selector(b"frame\0");
        #[cfg(target_arch = "x86_64")]
        {
            // Intel returns this 32-byte struct through a hidden pointer.
            let mut output = mem::MaybeUninit::uninit();
            objc_msgSend_stret(output.as_mut_ptr(), receiver, frame);
            output.assume_init()
        }
        #[cfg(target_arch = "aarch64")]
        {
            let msg: unsafe extern "C" fn(Object, Selector) -> Rect =
                mem::transmute(objc_msgSend as unsafe extern "C" fn());
            msg(receiver, frame)
        }
    }

    fn toggle_fullscreen(window: &Window, windowed: &mut Option<Windowed>) -> bool {
        // The example owns the minifb window and calls AppKit on the main thread.
        // minifb's native handle is the NSWindow retained for this borrow.
        let window = window.get_window_handle();
        assert!(!window.is_null());
        unsafe {
            let set_style: unsafe extern "C" fn(Object, Selector, usize) =
                mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let set_frame: unsafe extern "C" fn(Object, Selector, Rect, Bool) =
                mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let state = match windowed.take() {
                Some(saved) => saved,
                None => {
                    let screen: unsafe extern "C" fn(Object, Selector) -> Object =
                        mem::transmute(objc_msgSend as unsafe extern "C" fn());
                    let screen = screen(window, selector(b"screen\0"));
                    if screen.is_null() {
                        eprintln!("The window is not on a display.");
                        return false;
                    }
                    let style: unsafe extern "C" fn(Object, Selector) -> usize =
                        mem::transmute(objc_msgSend as unsafe extern "C" fn());
                    *windowed = Some(Windowed {
                        frame: frame(window),
                        style: style(window, selector(b"styleMask\0")),
                    });
                    // Set NSWindowStyleMaskBorderless on the existing window.
                    Windowed {
                        frame: frame(screen),
                        style: 0,
                    }
                }
            };
            set_style(window, selector(b"setStyleMask:\0"), state.style);
            set_frame(
                window,
                selector(b"setFrame:display:\0"),
                state.frame,
                DISPLAY,
            );
            let make_key: unsafe extern "C" fn(Object, Selector, Object) =
                mem::transmute(objc_msgSend as unsafe extern "C" fn());
            make_key(
                window,
                selector(b"makeKeyAndOrderFront:\0"),
                std::ptr::null_mut(),
            );
        }
        true
    }

    pub(super) fn run() {
        println!("Scroll over the graphics window in each phase.");
        println!("Option+Enter switches fullscreen/windowed. Escape exits.");

        let mut window = Window::new(
            "Scroll test: windowed",
            WIDTH,
            HEIGHT,
            WindowOptions {
                scale_mode: ScaleMode::Stretch,
                ..WindowOptions::default()
            },
        )
        .unwrap();
        window.set_target_fps(60);
        let mut buffer = vec![0; WIDTH * HEIGHT];
        let mut windowed = None;
        let mut stage = "windowed";
        let mut total_y = 0.0_f32;

        while window.is_open() && !window.is_key_down(Key::Escape) {
            // The moving stripe remains visible even when the title bar is gone.
            buffer.fill(0x20_28_38);
            let row =
                (HEIGHT as f32 * 0.5 - total_y * 12.0).rem_euclid((HEIGHT - 4) as f32) as usize;
            buffer[row * WIDTH..(row + 4) * WIDTH].fill(0xff_ff_ff);
            window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();

            if let Some((x, y)) = window.get_scroll_wheel() {
                total_y += y;
                println!("{stage}: dx={x:+.3} dy={y:+.3} total_y={total_y:+.3}");
                window.set_title(&format!("Scroll test: {stage}, total Y {total_y:+.3}"));
            }
            if window.is_open()
                && (window.is_key_down(Key::LeftAlt) || window.is_key_down(Key::RightAlt))
                && window.is_key_pressed(Key::Enter, KeyRepeat::No)
                && toggle_fullscreen(&window, &mut windowed)
            {
                stage = if windowed.is_some() {
                    "fullscreen"
                } else {
                    "restored"
                };
                println!("Now {stage}. Scroll again.");
                window.set_title(&format!("Scroll test: {stage}"));
            }
        }
    }
}
