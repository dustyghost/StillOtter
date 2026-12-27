//! Clipboard image ingress. Linux Wayland uses wl-paste; other desktops use arboard.
use crate::{domain::*, imaging};
use std::{io::Cursor, sync::Arc};
#[cfg(target_os = "linux")]
use std::{
    io::Read,
    process::{Command, Stdio},
};
pub fn from_rgba(
    width: usize,
    height: usize,
    bytes: Vec<u8>,
    center: Point,
) -> Result<Reference, String> {
    if width == 0
        || height == 0
        || width > 16000
        || height > 16000
        || width
            .checked_mul(height)
            .and_then(|n| n.checked_mul(4))
            .is_none_or(|n| n != bytes.len() || n > 128 * 1024 * 1024)
    {
        return Err("Clipboard image dimensions are invalid or exceed the memory limit".into());
    }
    let image = image::RgbaImage::from_raw(width as u32, height as u32, bytes)
        .ok_or("Invalid clipboard image")?;
    let mut png = Cursor::new(vec![]);
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    from_png(png.into_inner(), center)
}
fn from_png(data: Vec<u8>, center: Point) -> Result<Reference, String> {
    let image = imaging::decode(&data)?;
    let scale = (520. / image.width().max(image.height()) as f32).min(1.);
    Ok(Reference {
        id: id(),
        name: "Pasted image.png".into(),
        data: Arc::new(data),
        center,
        size: Point::new(image.width() as f32 * scale, image.height() as f32 * scale),
        angle: 0.,
        locked: false,
        clip: None,
        filters: Filters::default(),
    })
}
pub fn read(center: Point) -> Result<Reference, String> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        if let Ok(mut child) = Command::new("wl-paste")
            .args(["--type", "image/png", "--no-newline"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            let mut data = vec![];
            if let Some(stdout) = child.stdout.take() {
                let _ = stdout
                    .take(MAX_IMAGE_BYTES as u64 + 1)
                    .read_to_end(&mut data);
            }
            if data.len() > MAX_IMAGE_BYTES {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Clipboard image exceeds 20 MB".into());
            }
            if child.wait().is_ok_and(|s| s.success()) && !data.is_empty() {
                return from_png(data, center);
            }
        }
    }
    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| format!("Clipboard unavailable: {e}"))?;
    let image=clipboard.get_image().map_err(|_|"No raster image is available on the clipboard. Copy an image or screenshot first; use Images or drag and drop for files.".to_string())?;
    from_rgba(image.width, image.height, image.bytes.into_owned(), center)
}
