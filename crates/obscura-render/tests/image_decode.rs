//! Decode helpers behind the JS canvas `drawImage` <img> path: data URI
//! payload decoding and bounded straight-alpha RGBA rasterization.

use obscura_render::{data_uri_bytes, image_rgba8};

/// 2x2 solid red PNG (RGB channels, no alpha).
const RED_2X2_PNG_B64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEElEQVR4nGP4z8AARAwQCgAf7gP9i18U1AAAAABJRU5ErkJggg==";

/// A budget far above any fixture, so the cap tests stay about the caps.
const GENEROUS: usize = 64 * 1024 * 1024;

fn encode_png(img: image::RgbaImage) -> Vec<u8> {
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("encode PNG");
    png
}

#[test]
fn data_uri_bytes_decodes_base64_payload() {
    let bytes = data_uri_bytes(&format!("data:image/png;base64,{RED_2X2_PNG_B64}"))
        .expect("data URI payload");
    let (width, height, rows) = image_rgba8(&bytes, GENEROUS).expect("PNG decodes");
    assert_eq!((width, height), (2, 2));
    assert_eq!(rows.len(), 2 * 2 * 4);
    for pixel in rows.chunks_exact(4) {
        assert_eq!(pixel, [255, 0, 0, 255], "straight alpha, red, opaque");
    }
}

#[test]
fn data_uri_bytes_decodes_percent_escaped_payload() {
    let bytes = data_uri_bytes("data:text/plain,hello%20world").expect("percent payload");
    assert_eq!(bytes.as_ref(), b"hello world");
    assert!(
        image_rgba8(&bytes, GENEROUS).is_none(),
        "plain text is not a decodable image"
    );
}

#[test]
fn data_uri_bytes_rejects_non_data_sources() {
    assert!(data_uri_bytes("https://example.com/x.png").is_none());
    assert!(data_uri_bytes("data:image/png").is_none(), "no comma separator");
}

#[test]
fn image_rgba8_rejects_garbage() {
    assert!(image_rgba8(b"not an image", GENEROUS).is_none());
}

#[test]
fn image_rgba8_enforces_the_byte_budget() {
    let bytes =
        data_uri_bytes(&format!("data:image/png;base64,{RED_2X2_PNG_B64}")).expect("payload");
    // The 2x2 RGBA payload is 16 bytes; a 4-byte budget must refuse it.
    assert!(image_rgba8(&bytes, 4).is_none(), "budget below the RGBA size");
}

#[test]
fn image_rgba8_enforces_the_dimension_cap() {
    // 4097x2: one pixel past the 4096 cap the canvas surface budget implies.
    let png = encode_png(image::RgbaImage::from_pixel(4097, 2, image::Rgba([0, 0, 255, 255])));
    assert!(image_rgba8(&png, GENEROUS).is_none(), "width above the 4096 cap");
}

#[test]
fn image_rgba8_preserves_source_alpha() {
    // drawImage composites by source alpha, so a translucent pixel must stay
    // translucent in the decoded rows (an RGB-only source gains alpha 255).
    let png = encode_png(image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 0])));
    let (_, _, rows) = image_rgba8(&png, GENEROUS).expect("PNG decodes");
    for pixel in rows.chunks_exact(4) {
        assert_eq!(&pixel[..3], &[10, 20, 30]);
        assert_eq!(pixel[3], 0, "source alpha preserved");
    }
}