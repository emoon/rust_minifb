//! Regression test for https://github.com/emoon/rust_minifb/issues/415
//!
//! `transparency` used to AND `WS_EX_LAYERED` into the regular window style,
//! which wiped the caption buttons and frame bits and never made the window
//! layered. It must set `WS_EX_LAYERED` as an extended style, leave the
//! regular style alone, and set the layered attributes so the window paints.

#![cfg(windows)]

use minifb::{Window, WindowOptions};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winapi::{
    shared::windef::HWND,
    um::winuser::{
        GetLayeredWindowAttributes, GetWindowLongPtrW, GWL_EXSTYLE, GWL_STYLE, LWA_ALPHA,
        WS_CAPTION, WS_EX_LAYERED, WS_MINIMIZEBOX, WS_SYSMENU,
    },
};

#[test]
fn transparency_makes_a_layered_window_and_keeps_its_style() {
    let window = Window::new(
        "transparency test",
        64,
        64,
        WindowOptions {
            transparency: true,
            borderless: true,
            ..WindowOptions::default()
        },
    )
    .unwrap();

    let hwnd = match window.window_handle().unwrap().as_raw() {
        RawWindowHandle::Win32(handle) => handle.hwnd.get() as HWND,
        _ => unreachable!(),
    };

    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;

    assert_ne!(ex_style & WS_EX_LAYERED, 0, "window is not layered");
    assert_eq!(style & WS_CAPTION, WS_CAPTION, "caption was removed");
    assert_ne!(style & WS_SYSMENU, 0, "system menu was removed");
    assert_ne!(style & WS_MINIMIZEBOX, 0, "minimize box was removed");

    let mut key = 0;
    let mut alpha = 0;
    let mut flags = 0;
    let ok = unsafe { GetLayeredWindowAttributes(hwnd, &mut key, &mut alpha, &mut flags) };
    assert_ne!(ok, 0, "layered attributes were never set");
    assert_eq!(alpha, 255);
    assert_ne!(flags & LWA_ALPHA, 0);
}
