//! Decode a user PNG, require a real transparent cutout, and copy the original
//! bytes into app data. This module never opens a socket.

use std::fs::{self, File};
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};

use png::{ColorType, Decoder, Transformations};

const MAX_DIMENSION: u32 = 8192;
const MAX_PIXELS: u64 = 16_000_000;
const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const VISIBLE_ALPHA: u8 = 32;
const TRANSPARENT_ALPHA: u8 = 16;

#[derive(Debug)]
pub enum ImportError {
    Decode,
    NoAlpha,
    NoTransparency,
    NoVisiblePixels,
    TooLarge,
    Empty,
    Io(io::Error),
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Decode => write!(f, "not a decodable png"),
            Self::NoAlpha => write!(f, "png has no alpha channel"),
            Self::NoTransparency => write!(f, "png has no transparent pixels"),
            Self::NoVisiblePixels => write!(f, "png has no visible pixels"),
            Self::TooLarge => write!(f, "png is too large"),
            Self::Empty => write!(f, "png is empty"),
            Self::Io(err) => write!(f, "could not store png: {err}"),
        }
    }
}

impl std::error::Error for ImportError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteInfo {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

pub fn import_png(app_data: &Path, source: &Path) -> Result<SpriteInfo, ImportError> {
    let meta = fs::metadata(source).map_err(ImportError::Io)?;
    if !meta.is_file() {
        return Err(ImportError::Decode);
    }
    if meta.len() == 0 {
        return Err(ImportError::Empty);
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(ImportError::TooLarge);
    }
    let bytes = fs::read(source).map_err(ImportError::Io)?;
    let (width, height) = inspect_png(&bytes)?;
    let destination = crate::paths::sprite_path(app_data);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(ImportError::Io)?;
    }
    atomic_write(&destination, &bytes)?;
    Ok(SpriteInfo {
        path: destination,
        width,
        height,
    })
}

pub fn load_sprite(app_data: &Path) -> Option<SpriteInfo> {
    let path = crate::paths::sprite_path(app_data);
    let bytes = fs::read(&path).ok()?;
    let (width, height) = inspect_png(&bytes).ok()?;
    Some(SpriteInfo {
        path,
        width,
        height,
    })
}

pub fn inspect_png(bytes: &[u8]) -> Result<(u32, u32), ImportError> {
    if bytes.is_empty() {
        return Err(ImportError::Empty);
    }
    let (width, height) = read_ihdr_size(bytes)?;
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| ImportError::Decode)?;
    let mut buffer = vec![0u8; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|_| ImportError::Decode)?;
    if info.width != width || info.height != height || info.bit_depth != png::BitDepth::Eight {
        return Err(ImportError::Decode);
    }
    let channels = match info.color_type {
        ColorType::Rgba => 4,
        ColorType::GrayscaleAlpha => 2,
        _ => return Err(ImportError::NoAlpha),
    };
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(channels))
        .ok_or(ImportError::TooLarge)?;
    if buffer.len() < expected {
        return Err(ImportError::Decode);
    }
    let mut visible = false;
    let mut transparent = false;
    for pixel in buffer[..expected].chunks_exact(channels) {
        let alpha = pixel[channels - 1];
        if alpha > VISIBLE_ALPHA {
            visible = true;
        }
        if alpha < TRANSPARENT_ALPHA {
            transparent = true;
        }
        if visible && transparent {
            break;
        }
    }
    if !visible {
        return Err(ImportError::NoVisiblePixels);
    }
    if !transparent {
        return Err(ImportError::NoTransparency);
    }
    Ok((width, height))
}

fn read_ihdr_size(bytes: &[u8]) -> Result<(u32, u32), ImportError> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return Err(ImportError::Decode);
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if width == 0 || height == 0 {
        return Err(ImportError::Decode);
    }
    if width > MAX_DIMENSION
        || height > MAX_DIMENSION
        || u64::from(width) * u64::from(height) > MAX_PIXELS
    {
        return Err(ImportError::TooLarge);
    }
    Ok((width, height))
}

fn atomic_write(destination: &Path, bytes: &[u8]) -> Result<(), ImportError> {
    let temporary = destination.with_file_name(".fish.png.writing");
    let write_result = (|| -> Result<(), ImportError> {
        let mut file = File::create(&temporary).map_err(ImportError::Io)?;
        file.write_all(bytes).map_err(ImportError::Io)?;
        file.sync_all().map_err(ImportError::Io)?;
        replace_file(&temporary, destination).map_err(ImportError::Io)
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    write_result
}

fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
    match fs::rename(temporary, destination) {
        Ok(()) => Ok(()),
        Err(_err) if destination.exists() => {
            let backup = destination.with_file_name(".fish.png.bak");
            let _ = fs::remove_file(&backup);
            fs::rename(destination, &backup)?;
            if let Err(rename_err) = fs::rename(temporary, destination) {
                let _ = fs::rename(&backup, destination);
                return Err(rename_err);
            }
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use png::Encoder;

    fn encode(width: u32, height: u32, color: ColorType, pixels: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = Encoder::new(&mut out, width, height);
            encoder.set_color(color);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(pixels).unwrap();
        }
        out
    }

    fn rgba(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        encode(width, height, ColorType::Rgba, pixels)
    }

    fn cutout_png() -> Vec<u8> {
        let mut pixels = vec![0u8; 4 * 4 * 4];
        for y in 1..3 {
            for x in 1..3 {
                let i = (y * 4 + x) * 4;
                pixels[i] = 20;
                pixels[i + 1] = 120;
                pixels[i + 2] = 160;
                pixels[i + 3] = 255;
            }
        }
        rgba(4, 4, &pixels)
    }

    #[test]
    fn rejects_garbage_empty_and_truncated() {
        assert!(matches!(inspect_png(b""), Err(ImportError::Empty)));
        assert!(matches!(inspect_png(b"hello"), Err(ImportError::Decode)));
        assert!(matches!(
            inspect_png(b"\x89PNG\r\n\x1a\n"),
            Err(ImportError::Decode)
        ));
    }

    #[test]
    fn rejects_rgb_without_alpha() {
        let bytes = encode(
            2,
            2,
            ColorType::Rgb,
            &[255, 0, 0, 0, 255, 0, 0, 0, 255, 1, 2, 3],
        );
        assert!(matches!(inspect_png(&bytes), Err(ImportError::NoAlpha)));
    }

    #[test]
    fn rejects_opaque_rgba() {
        let pixels = vec![10u8, 20, 30, 255].repeat(4);
        let bytes = rgba(2, 2, &pixels);
        assert!(matches!(
            inspect_png(&bytes),
            Err(ImportError::NoTransparency)
        ));
    }

    #[test]
    fn rejects_fully_transparent_rgba() {
        let pixels = vec![10u8, 20, 30, 0].repeat(4);
        let bytes = rgba(2, 2, &pixels);
        assert!(matches!(
            inspect_png(&bytes),
            Err(ImportError::NoVisiblePixels)
        ));
    }

    #[test]
    fn accepts_a_cutout_with_visible_and_transparent_pixels() {
        assert_eq!(inspect_png(&cutout_png()).unwrap(), (4, 4));
    }

    #[test]
    fn accepts_grayscale_with_alpha() {
        let mut pixels = vec![0u8; 4 * 2];
        pixels[2] = 200;
        pixels[3] = 255;
        let bytes = encode(2, 2, ColorType::GrayscaleAlpha, &pixels);
        assert_eq!(inspect_png(&bytes).unwrap(), (2, 2));
    }

    #[test]
    fn accepts_indexed_png_with_transparency() {
        let mut out = Vec::new();
        {
            let mut encoder = Encoder::new(&mut out, 2, 2);
            encoder.set_color(ColorType::Indexed);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_palette(vec![0, 0, 0, 30, 140, 160]);
            encoder.set_trns(vec![0, 255]);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[0, 1, 0, 0]).unwrap();
        }
        assert_eq!(inspect_png(&out).unwrap(), (2, 2));
    }

    #[test]
    fn rejects_an_indexed_png_without_transparency() {
        let mut out = Vec::new();
        {
            let mut encoder = Encoder::new(&mut out, 1, 1);
            encoder.set_color(ColorType::Indexed);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_palette(vec![30, 140, 160]);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[0]).unwrap();
        }
        assert!(matches!(inspect_png(&out), Err(ImportError::NoAlpha)));
    }

    #[test]
    fn rejects_a_huge_header_before_decoding_pixels() {
        let mut bytes = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&9000u32.to_be_bytes());
        bytes.extend_from_slice(&9000u32.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(inspect_png(&bytes), Err(ImportError::TooLarge)));
    }

    #[test]
    fn import_copies_bytes_under_app_data_and_replaces_in_place() {
        let root = crate::test_support::scratch("import");
        let app = root.join("app");
        let source_dir = root.join("picked");
        fs::create_dir_all(&source_dir).unwrap();
        let first = source_dir.join("..odd name...png");
        let second = source_dir.join("another.png");
        let first_bytes = cutout_png();
        let mut second_pixels = vec![0u8; 3 * 2 * 4];
        second_pixels[7] = 255;
        let second_bytes = rgba(3, 2, &second_pixels);
        fs::write(&first, &first_bytes).unwrap();
        fs::write(&second, &second_bytes).unwrap();

        let imported = import_png(&app, &first).unwrap();
        assert_eq!(imported.path, crate::paths::sprite_path(&app));
        assert_eq!(imported.width, 4);
        assert_eq!(fs::read(&imported.path).unwrap(), first_bytes);
        let names = sprite_dir_names(&app);
        assert_eq!(names, vec!["fish.png".to_string()]);

        let replaced = import_png(&app, &second).unwrap();
        assert_eq!(replaced.path, imported.path);
        assert_eq!(replaced.width, 3);
        assert_eq!(replaced.height, 2);
        assert_eq!(fs::read(&replaced.path).unwrap(), second_bytes);
        assert_eq!(sprite_dir_names(&app), vec!["fish.png".to_string()]);
        assert!(load_sprite(&app).unwrap().path == replaced.path);
    }

    #[test]
    fn a_rejected_import_leaves_the_previous_sprite() {
        let root = crate::test_support::scratch("keep");
        let app = root.join("app");
        let good = root.join("good.png");
        let bad = root.join("bad.png");
        let good_bytes = cutout_png();
        fs::write(&good, &good_bytes).unwrap();
        fs::write(
            &bad,
            encode(2, 2, ColorType::Rgb, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2]),
        )
        .unwrap();
        import_png(&app, &good).unwrap();
        let err = import_png(&app, &bad).unwrap_err();
        assert!(matches!(err, ImportError::NoAlpha));
        assert_eq!(
            fs::read(crate::paths::sprite_path(&app)).unwrap(),
            good_bytes
        );
        assert_eq!(sprite_dir_names(&app), vec!["fish.png".to_string()]);
    }

    fn sprite_dir_names(app: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(app.join("sprites"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}
