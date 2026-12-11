//! Decode helpers behind the JS canvas `drawImage` <img> path: data URI
//! payload decoding and native-size straight-alpha RGBA rasterization.

use obscura_render::{data_uri_bytes, decode_image_rgba};

/// 2x2 solid red PNG (RGB channels, no alpha).
const RED_2X2_PNG_B64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEElEQVR4nGP4z8AARAwQCgAf7gP9i18U1AAAAABJRU5ErkJggg==";

#[test]
fn data_uri_bytes_decodes_base64_payload() {
    let bytes = data_uri_bytes(&format!("data:image/png;base64,{RED_2X2_PNG_B64}"))
        .expect("data URI payload");
    let (width, height, rows) = decode_image_rgba(&bytes).expect("PNG decodes");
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
        decode_image_rgba(&bytes).is_none(),
        "plain text is not a decodable image"
    );
}

#[test]
fn data_uri_bytes_rejects_non_data_sources() {
    assert!(data_uri_bytes("https://example.com/x.png").is_none());
    assert!(data_uri_bytes("data:image/png").is_none(), "no comma separator");
}

#[test]
fn decode_image_rgba_rejects_garbage() {
    assert!(decode_image_rgba(b"not an image").is_none());
}