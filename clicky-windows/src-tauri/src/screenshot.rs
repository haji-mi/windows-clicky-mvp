use image::{DynamicImage, ImageBuffer, ImageFormat, Rgba};
use screenshots::Screen;

#[derive(Debug)]
pub enum ScreenshotError {
    Capture(String),
    Encode(String),
}

impl std::fmt::Display for ScreenshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Capture(message) => write!(f, "screenshot capture failed: {message}"),
            Self::Encode(message) => write!(f, "screenshot encoding failed: {message}"),
        }
    }
}

pub fn capture_primary_screen_png() -> Result<Vec<u8>, ScreenshotError> {
    let screens = Screen::all().map_err(|error| ScreenshotError::Capture(error.to_string()))?;
    let primary = screens
        .first()
        .ok_or_else(|| ScreenshotError::Capture("no screens detected".to_string()))?;

    let capture = primary
        .capture()
        .map_err(|error| ScreenshotError::Capture(error.to_string()))?;

    let width = capture.width();
    let height = capture.height();
    let rgba = capture.to_vec();

    let image_buffer: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_raw(width, height, rgba)
        .ok_or_else(|| {
        ScreenshotError::Capture("failed to build image buffer from raw bytes".to_string())
    })?;

    let dynamic_image = DynamicImage::ImageRgba8(image_buffer);
    let mut bytes = std::io::Cursor::new(Vec::new());
    dynamic_image
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|error| ScreenshotError::Encode(error.to_string()))?;

    Ok(bytes.into_inner())
}
