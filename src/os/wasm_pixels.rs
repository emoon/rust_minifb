/// Convert 0RGB to canvas RGBA, reusing the output buffer between frames.
pub(super) fn fill_rgba(pixels: &[u32], transparency: bool, rgba: &mut Vec<u8>) {
    rgba.resize(pixels.len() * 4, 0);
    for (pixel, dst) in pixels.iter().zip(rgba.chunks_exact_mut(4)) {
        let [alpha, red, green, blue] = pixel.to_be_bytes();
        dst.copy_from_slice(&[red, green, blue, if transparency { alpha } else { 255 }]);
    }
}

#[test]
fn opaque_pixels_ignore_the_high_byte() {
    let mut rgba = Vec::new();
    fill_rgba(&[0x00ff0000, 0x000000ff, 0x7f123456], false, &mut rgba);
    assert_eq!(
        rgba,
        [255, 0, 0, 255, 0, 0, 255, 255, 0x12, 0x34, 0x56, 255]
    );
}

#[test]
fn transparent_pixels_keep_their_alpha() {
    let mut rgba = vec![255; 12];
    fill_rgba(&[0x7f123456, 0x0000ff00], true, &mut rgba);
    assert_eq!(rgba, [0x12, 0x34, 0x56, 0x7f, 0, 255, 0, 0]);
}
