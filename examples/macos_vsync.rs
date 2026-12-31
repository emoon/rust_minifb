//! Press V to toggle Metal VSync and Escape to quit.
//! Run with `cargo run --release --example macos_vsync`.

#[cfg(target_os = "macos")]
fn main() -> minifb::Result<()> {
    use minifb::{Key, KeyRepeat, Window, WindowOptions};
    use std::time::Instant;

    const WIDTH: usize = 640;
    const HEIGHT: usize = 360;
    const BAR_WIDTH: usize = 48;
    const VSYNC_ON: &str = "Metal VSync ON | V: Toggle | Esc: Quit";
    const VSYNC_OFF: &str = "Metal VSync OFF | V: Toggle | Esc: Quit";

    let mut buffer = vec![0; WIDTH * HEIGHT];
    let mut window = Window::new(VSYNC_ON, WIDTH, HEIGHT, WindowOptions::default())?;
    let mut vsync = true;
    window.set_target_fps(0);
    window.set_vsync(vsync)?;
    let start = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        if window.is_key_pressed(Key::V, KeyRepeat::No) {
            vsync = !vsync;
            window.set_vsync(vsync)?;
            window.set_title(if vsync { VSYNC_ON } else { VSYNC_OFF });
        }

        let offset = (start.elapsed().as_secs_f64() * 800.0) as usize;
        for (x, pixel) in buffer[..WIDTH].iter_mut().enumerate() {
            *pixel = if (x + offset) % (2 * BAR_WIDTH) < BAR_WIDTH {
                0x001d2935
            } else {
                0x00ffd66b
            };
        }
        for y in 1..HEIGHT {
            buffer.copy_within(..WIDTH, y * WIDTH);
        }
        window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This example requires macOS.");
}
