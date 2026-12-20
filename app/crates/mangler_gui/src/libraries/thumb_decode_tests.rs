//! Pure dispatch tests for library thumbnail decode (no heavy fixtures).

use std::path::Path;

use super::thumb_dispatch_kind;

#[test]
fn dispatch_jpeg_uses_scaled_path() {
    assert_eq!(thumb_dispatch_kind(Path::new("photo.JPG")), "jpeg_scaled");
    assert_eq!(thumb_dispatch_kind(Path::new("photo.jpeg")), "jpeg_scaled");
}

#[test]
fn dispatch_png_uses_image_crate() {
    assert_eq!(thumb_dispatch_kind(Path::new("a.png")), "image_crate");
    assert_eq!(thumb_dispatch_kind(Path::new("a.tif")), "image_crate");
}

#[test]
fn dispatch_special_formats_use_float_path() {
    assert_eq!(thumb_dispatch_kind(Path::new("a.jxl")), "float_image");
    assert_eq!(thumb_dispatch_kind(Path::new("a.psd")), "float_image");
}

#[test]
fn dispatch_heif_tries_embedded_thumbnail() {
    assert_eq!(thumb_dispatch_kind(Path::new("a.heic")), "heif_thumbnail");
    assert_eq!(thumb_dispatch_kind(Path::new("a.HEIF")), "heif_thumbnail");
}

/// A HEIC with no embedded thumbnail falls back to the full decode (which
/// fits the image to [`LIBRARY_THUMB_MAX`](super::LIBRARY_THUMB_MAX)).
#[test]
fn decode_heic_without_thumbnail_falls_back() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mangler_core/test_data/flat_red_64.heic"
    ));
    let (pixels, size) = super::decode_thumb(path).expect("heic thumb");
    let max = super::LIBRARY_THUMB_MAX as usize;
    assert_eq!(size, [max, max], "square source, fitted");
    assert_eq!(size[0] * size[1] * 4, pixels.len());
    for px in pixels.chunks_exact(4) {
        assert!(px[0] >= 250 && px[1] <= 4 && px[2] <= 4 && px[3] == 255, "{px:?}");
    }
}

#[test]
fn decode_tiny_png_roundtrip() {
    let dir = std::env::temp_dir().join(format!(
        "mangler_thumb_decode_{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("tiny.png");
    let img = image::RgbImage::from_pixel(64, 48, image::Rgb([10u8, 20, 30]));
    img.save(&path).unwrap();

    let (pixels, size) = super::decode_thumb(&path).expect("png thumb");
    assert_eq!(size[0] * size[1] * 4, pixels.len());
    assert!(size[0] <= crate::libraries::thumb_decode::LIBRARY_THUMB_MAX as usize);
    assert!(size[1] <= crate::libraries::thumb_decode::LIBRARY_THUMB_MAX as usize);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn decode_jpeg_scaled_roundtrip() {
    let dir = std::env::temp_dir().join(format!(
        "mangler_thumb_jpeg_{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("big.jpg");
    // 512×512 is enough to exercise the scaled path without a multi-MP fixture.
    let img = image::RgbImage::from_fn(512, 512, |x, y| {
        image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
    });
    img.save_with_format(&path, image::ImageFormat::Jpeg).unwrap();

    let (pixels, size) = super::decode_thumb(&path).expect("jpeg thumb");
    assert_eq!(size[0] * size[1] * 4, pixels.len());
    assert!(size[0] <= crate::libraries::thumb_decode::LIBRARY_THUMB_MAX as usize);
    assert!(size[1] <= crate::libraries::thumb_decode::LIBRARY_THUMB_MAX as usize);
    assert!(size[0] >= 8 && size[1] >= 8);

    let _ = std::fs::remove_dir_all(&dir);
}
