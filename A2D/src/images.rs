//! CPU RGBA images and typed generational image/texture handles.
use crate::{
    Color,
    fonts::{FontError, FontStore, TextRaster},
};
use image::{
    ImageFormat, RgbaImage,
    imageops::{self, FilterType},
};
use std::{path::Path, sync::Arc};

const MAX_PIXELS: u64 = 64 * 1024 * 1024;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    InvalidDimensions,
    TooLarge,
    InvalidHandle,
    OutOfBounds,
    InvalidCrop,
    InvalidRotation,
    UnsupportedFormat,
    Io,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Filter {
    Nearest,
    Linear,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wrap {
    Clamp,
    Repeat,
    Mirror,
}
#[derive(Debug, Clone)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}
impl ImageData {
    pub fn create(width: u32, height: u32, color: Color) -> Result<Self, ImageError> {
        let bytes = checked_bytes(width, height)?;
        let mut pixels = vec![0; bytes];
        for px in pixels.chunks_exact_mut(4) {
            px.copy_from_slice(&[color.r, color.g, color.b, color.a]);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, ImageError> {
        let bytes = checked_bytes(width, height)?;
        if pixels.len() != bytes {
            return Err(ImageError::InvalidDimensions);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }
    pub fn color(&self, x: i64, y: i64) -> Result<Color, ImageError> {
        let i = self.pixel_index(x, y)?;
        Ok(Color::rgba(
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ))
    }
    pub fn set_color(&mut self, x: i64, y: i64, color: Color) -> Result<(), ImageError> {
        let i = self.pixel_index(x, y)?;
        self.pixels[i..i + 4].copy_from_slice(&[color.r, color.g, color.b, color.a]);
        Ok(())
    }
    fn pixel_index(&self, x: i64, y: i64) -> Result<usize, ImageError> {
        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
            return Err(ImageError::OutOfBounds);
        }
        Ok(((y as u64 * self.width as u64 + x as u64) * 4) as usize)
    }
    pub fn resize(&mut self, w: u32, h: u32) -> Result<(), ImageError> {
        checked_bytes(w, h)?;
        let src = RgbaImage::from_raw(self.width, self.height, std::mem::take(&mut self.pixels))
            .ok_or(ImageError::InvalidDimensions)?;
        self.pixels = imageops::resize(&src, w, h, FilterType::Triangle).into_raw();
        self.width = w;
        self.height = h;
        Ok(())
    }
    pub fn crop(&mut self, x: u32, y: u32, w: u32, h: u32) -> Result<(), ImageError> {
        checked_bytes(w, h)?;
        if x.checked_add(w).is_none_or(|r| r > self.width)
            || y.checked_add(h).is_none_or(|b| b > self.height)
        {
            return Err(ImageError::InvalidCrop);
        }
        let src = RgbaImage::from_raw(self.width, self.height, std::mem::take(&mut self.pixels))
            .ok_or(ImageError::InvalidDimensions)?;
        let cropped = imageops::crop_imm(&src, x, y, w, h).to_image();
        self.width = w;
        self.height = h;
        self.pixels = cropped.into_raw();
        Ok(())
    }
    pub fn flip(&mut self, horizontal: bool, vertical: bool) {
        let Some(src) =
            RgbaImage::from_raw(self.width, self.height, std::mem::take(&mut self.pixels))
        else {
            return;
        };
        let out = match (horizontal, vertical) {
            (true, true) => imageops::rotate180(&src),
            (true, false) => imageops::flip_horizontal(&src),
            (false, true) => imageops::flip_vertical(&src),
            (false, false) => src,
        };
        self.pixels = out.into_raw();
    }
    pub fn rotate(&mut self, degrees: f32) -> Result<(), ImageError> {
        if !degrees.is_finite() {
            return Err(ImageError::InvalidRotation);
        }
        let normalized = degrees.rem_euclid(360.);
        let exact = (normalized / 90.).round();
        if (normalized - exact * 90.).abs() < 1e-5 {
            let src =
                RgbaImage::from_raw(self.width, self.height, std::mem::take(&mut self.pixels))
                    .ok_or(ImageError::InvalidDimensions)?;
            let out = match exact as u8 % 4 {
                0 => src,
                1 => imageops::rotate90(&src),
                2 => imageops::rotate180(&src),
                _ => imageops::rotate270(&src),
            };
            self.width = out.width();
            self.height = out.height();
            self.pixels = out.into_raw();
            return Ok(());
        }
        let src = RgbaImage::from_raw(self.width, self.height, std::mem::take(&mut self.pixels))
            .ok_or(ImageError::InvalidDimensions)?;
        let angle = normalized.to_radians();
        let (sin, cos) = angle.sin_cos();
        let w = (self.width as f32 * cos.abs() + self.height as f32 * sin.abs())
            .ceil()
            .max(1.) as u32;
        let h = (self.height as f32 * cos.abs() + self.width as f32 * sin.abs())
            .ceil()
            .max(1.) as u32;
        checked_bytes(w, h)?;
        let mut out = RgbaImage::new(w, h);
        let (sx, sy) = (self.width as f32 * 0.5, self.height as f32 * 0.5);
        let (dx, dy) = (w as f32 * 0.5, h as f32 * 0.5);
        for y in 0..h {
            for x in 0..w {
                let (rx, ry) = (x as f32 + 0.5 - dx, y as f32 + 0.5 - dy);
                let ix = (rx * cos + ry * sin + sx).floor() as i64;
                let iy = (-rx * sin + ry * cos + sy).floor() as i64;
                if ix >= 0 && iy >= 0 && ix < self.width as i64 && iy < self.height as i64 {
                    out.put_pixel(x, y, *src.get_pixel(ix as u32, iy as u32));
                }
            }
        }
        self.width = w;
        self.height = h;
        self.pixels = out.into_raw();
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, ImageError> {
        let mut reader = image::ImageReader::open(path).map_err(|_| ImageError::Io)?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(16384);
        limits.max_image_height = Some(16384);
        limits.max_alloc = Some(MAX_PIXELS * 4);
        reader.limits(limits);
        let format = reader
            .format()
            .or_else(|| ImageFormat::from_path(path).ok())
            .ok_or(ImageError::UnsupportedFormat)?;
        if !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp | ImageFormat::Tga
        ) {
            return Err(ImageError::UnsupportedFormat);
        }
        let decoded = reader.decode().map_err(|_| ImageError::Io)?.to_rgba8();
        checked_bytes(decoded.width(), decoded.height())?;
        Ok(Self {
            width: decoded.width(),
            height: decoded.height(),
            pixels: decoded.into_raw(),
        })
    }
    pub fn export(&self, path: &Path) -> Result<(), ImageError> {
        let format = ImageFormat::from_path(path).map_err(|_| ImageError::UnsupportedFormat)?;
        if !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp | ImageFormat::Tga
        ) {
            return Err(ImageError::UnsupportedFormat);
        }
        image::save_buffer_with_format(
            path,
            &self.pixels,
            self.width,
            self.height,
            image::ColorType::Rgba8,
            format,
        )
        .map_err(|_| ImageError::Io)
    }
}
fn checked_bytes(w: u32, h: u32) -> Result<usize, ImageError> {
    if w == 0 || h == 0 {
        return Err(ImageError::InvalidDimensions);
    }
    let pixels = (w as u64)
        .checked_mul(h as u64)
        .ok_or(ImageError::TooLarge)?;
    if pixels > MAX_PIXELS {
        return Err(ImageError::TooLarge);
    }
    usize::try_from(pixels.checked_mul(4).ok_or(ImageError::TooLarge)?)
        .map_err(|_| ImageError::TooLarge)
}

#[derive(Debug, Clone)]
struct Slot<T> {
    generation: u32,
    value: Option<T>,
}
#[derive(Debug, Clone)]
pub(crate) struct Table<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    kind: u8,
}
impl<T> Table<T> {
    pub(crate) fn new(kind: u8) -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            kind,
        }
    }
    pub(crate) fn insert(&mut self, value: T) -> i64 {
        let index = if let Some(i) = self.free.pop() {
            self.slots[i as usize].value = Some(value);
            i
        } else {
            self.slots.push(Slot {
                generation: 1,
                value: Some(value),
            });
            (self.slots.len() - 1) as u32
        };
        encode(index, self.slots[index as usize].generation, self.kind)
    }
    pub(crate) fn get(&self, id: i64) -> Option<&T> {
        let (index, generation, kind) = decode(id)?;
        if kind != self.kind {
            return None;
        }
        let s = self.slots.get(index as usize)?;
        (s.generation == generation)
            .then_some(s.value.as_ref())
            .flatten()
    }
    pub(crate) fn get_mut(&mut self, id: i64) -> Option<&mut T> {
        let (index, generation, kind) = decode(id)?;
        if kind != self.kind {
            return None;
        }
        let s = self.slots.get_mut(index as usize)?;
        if s.generation == generation {
            s.value.as_mut()
        } else {
            None
        }
    }
    pub(crate) fn remove(&mut self, id: i64) -> Option<T> {
        let (index, generation, kind) = decode(id)?;
        if kind != self.kind {
            return None;
        }
        let s = self.slots.get_mut(index as usize)?;
        if s.generation != generation {
            return None;
        }
        let value = s.value.take()?;
        s.generation = s.generation.wrapping_add(1).max(1) & 0x0fff_ffff;
        if s.generation == 0 {
            s.generation = 1
        }
        self.free.push(index);
        Some(value)
    }
    pub(crate) fn live_ids(&self) -> Vec<i64> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                slot.value
                    .as_ref()
                    .map(|_| encode(i as u32, slot.generation, self.kind))
            })
            .collect()
    }
}
fn encode(index: u32, generation: u32, kind: u8) -> i64 {
    (((kind as u64 & 0xf) << 58)
        | ((generation as u64 & 0x0fff_ffff) << 30)
        | (index as u64 & 0x3fff_ffff)) as i64
}
fn decode(id: i64) -> Option<(u32, u32, u8)> {
    if id <= 0 {
        return None;
    }
    let raw = id as u64;
    let index = (raw & 0x3fff_ffff) as u32;
    let generation = ((raw >> 30) & 0x0fff_ffff) as u32;
    let kind = ((raw >> 58) & 0xf) as u8;
    (generation != 0).then_some((index, generation, kind))
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureData {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<[u8]>,
    pub identity: u64,
}
#[derive(Debug, Clone)]
pub struct TextureResource {
    pub data: Arc<TextureData>,
    pub filter: Filter,
    pub wrap: Wrap,
}
#[derive(Debug)]
pub struct Resources {
    images: Table<ImageData>,
    textures: Table<TextureResource>,
    next_identity: u64,
    pub fonts: FontStore,
    pub audio: crate::audio::AudioSystem,
    pub physics: crate::physics::PhysicsSystem,
}
impl Default for Resources {
    fn default() -> Self {
        Self {
            images: Table::new(0),
            textures: Table::new(1),
            next_identity: 0,
            fonts: FontStore::default(),
            audio: crate::audio::AudioSystem::default(),
            physics: crate::physics::PhysicsSystem::default(),
        }
    }
}
impl Resources {
    pub fn create_image(&mut self, w: u32, h: u32, c: Color) -> Result<i64, ImageError> {
        Ok(self.images.insert(ImageData::create(w, h, c)?))
    }
    pub fn load_image(&mut self, p: &Path) -> Result<i64, ImageError> {
        Ok(self.images.insert(ImageData::load(p)?))
    }
    pub fn image(&self, id: i64) -> Result<&ImageData, ImageError> {
        self.images.get(id).ok_or(ImageError::InvalidHandle)
    }
    pub fn image_mut(&mut self, id: i64) -> Result<&mut ImageData, ImageError> {
        self.images.get_mut(id).ok_or(ImageError::InvalidHandle)
    }
    pub fn unload_image(&mut self, id: i64) -> Result<(), ImageError> {
        self.images
            .remove(id)
            .map(|_| ())
            .ok_or(ImageError::InvalidHandle)
    }
    pub fn create_texture(&mut self, image: i64) -> Result<i64, ImageError> {
        let (width, height, pixels) = {
            let i = self.image(image)?;
            (i.width, i.height, i.pixels.clone())
        };
        self.next_identity += 1;
        let data = Arc::new(TextureData {
            width,
            height,
            pixels: Arc::from(pixels),
            identity: self.next_identity,
        });
        Ok(self.textures.insert(TextureResource {
            data,
            filter: Filter::Linear,
            wrap: Wrap::Clamp,
        }))
    }
    pub fn load_texture(&mut self, path: &Path) -> Result<i64, ImageError> {
        let image = ImageData::load(path)?;
        self.next_identity += 1;
        let data = Arc::new(TextureData {
            width: image.width,
            height: image.height,
            pixels: Arc::from(image.pixels),
            identity: self.next_identity,
        });
        Ok(self.textures.insert(TextureResource {
            data,
            filter: Filter::Linear,
            wrap: Wrap::Clamp,
        }))
    }
    pub fn texture(&self, id: i64) -> Result<&TextureResource, ImageError> {
        self.textures.get(id).ok_or(ImageError::InvalidHandle)
    }
    pub fn unload_texture(&mut self, id: i64) -> Result<(), ImageError> {
        self.textures
            .remove(id)
            .map(|_| ())
            .ok_or(ImageError::InvalidHandle)
    }
    pub fn update_texture(&mut self, id: i64, image: i64) -> Result<(), ImageError> {
        let (width, height, pixels) = {
            let i = self.image(image)?;
            (i.width, i.height, i.pixels.clone())
        };
        let old = self.texture(id)?;
        if width != old.data.width || height != old.data.height {
            return Err(ImageError::InvalidDimensions);
        }
        self.next_identity += 1;
        let data = Arc::new(TextureData {
            width,
            height,
            pixels: Arc::from(pixels),
            identity: self.next_identity,
        });
        let t = self.textures.get_mut(id).ok_or(ImageError::InvalidHandle)?;
        t.data = data;
        Ok(())
    }
    pub fn set_filter(&mut self, id: i64, filter: Filter) -> Result<(), ImageError> {
        self.textures
            .get_mut(id)
            .ok_or(ImageError::InvalidHandle)?
            .filter = filter;
        Ok(())
    }
    pub fn set_wrap(&mut self, id: i64, wrap: Wrap) -> Result<(), ImageError> {
        self.textures
            .get_mut(id)
            .ok_or(ImageError::InvalidHandle)?
            .wrap = wrap;
        Ok(())
    }

    pub fn load_font(&mut self, path: &Path) -> Result<i64, FontError> {
        self.fonts.load(path)
    }
    pub fn unload_font(&mut self, id: i64) -> Result<(), FontError> {
        self.fonts.unload(id)
    }
    pub fn set_default_font(&mut self, id: i64) -> Result<(), FontError> {
        self.fonts.set_default(id)
    }
    pub fn layout_text(
        &mut self,
        font: Option<i64>,
        text: &str,
        size: f32,
        spacing: f32,
        line_spacing: f32,
        wrap_width: Option<f32>,
    ) -> Result<TextRaster, FontError> {
        self.fonts.layout(
            &mut self.next_identity,
            font,
            text,
            size,
            spacing,
            line_spacing,
            wrap_width,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageHandle(pub i64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureHandle(pub i64);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pixels_crop_resize_flip_rotate_preserve_rgba() {
        let mut i = ImageData::create(2, 2, Color::rgba(1, 2, 3, 4)).unwrap();
        i.set_color(1, 0, Color::rgba(9, 8, 7, 6)).unwrap();
        assert_eq!(i.color(1, 0).unwrap(), Color::rgba(9, 8, 7, 6));
        i.flip(true, false);
        assert_eq!(i.color(0, 0).unwrap(), Color::rgba(9, 8, 7, 6));
        i.crop(0, 0, 1, 2).unwrap();
        assert_eq!((i.width, i.height), (1, 2));
        i.resize(2, 4).unwrap();
        assert_eq!((i.width, i.height), (2, 4));
        i.rotate(90.).unwrap();
        assert_eq!((i.width, i.height), (4, 2));
        assert_eq!(i.color(0, 0).unwrap().a, 4);
    }
    #[test]
    fn dimensions_coordinates_and_paths_are_validated() {
        assert!(ImageData::create(0, 2, Color::WHITE).is_err());
        assert!(ImageData::create(u32::MAX, u32::MAX, Color::WHITE).is_err());
        let i = ImageData::create(2, 2, Color::WHITE).unwrap();
        assert_eq!(i.color(-1, 0), Err(ImageError::OutOfBounds));
        assert!(i.clone().export(Path::new("unsupported.xyz")).is_err());
        assert!(ImageData::load(Path::new("missing-a2d-test.png")).is_err());
        let mut i = ImageData::create(2, 2, Color::TRANSPARENT).unwrap();
        assert_eq!(i.crop(1, 1, 2, 2), Err(ImageError::InvalidCrop));
        assert_eq!(i.rotate(f32::NAN), Err(ImageError::InvalidRotation));
    }
    #[test]
    fn export_reload_keeps_rgba_and_corrupt_data_fails() {
        let mut image = ImageData::create(2, 1, Color::TRANSPARENT).unwrap();
        image.set_color(1, 0, Color::rgba(9, 8, 7, 6)).unwrap();
        let path =
            std::env::temp_dir().join(format!("a2d-image-roundtrip-{}.png", std::process::id()));
        image.export(&path).unwrap();
        let loaded = ImageData::load(&path).unwrap();
        assert_eq!(loaded.color(1, 0).unwrap(), Color::rgba(9, 8, 7, 6));
        let _ = std::fs::remove_file(path);
        let bad =
            std::env::temp_dir().join(format!("a2d-image-corrupt-{}.png", std::process::id()));
        std::fs::write(&bad, b"broken").unwrap();
        assert!(ImageData::load(&bad).is_err());
        let _ = std::fs::remove_file(bad);
    }
    #[test]
    fn generations_reject_stale_and_wrong_table_handles() {
        let mut r = Resources::default();
        let a = r.create_image(1, 1, Color::WHITE).unwrap();
        let texture = r.create_texture(a).unwrap();
        r.unload_image(a).unwrap();
        assert!(r.image(a).is_err());
        assert!(r.image(texture).is_err());
        let newer = r.create_image(1, 1, Color::BLACK).unwrap();
        assert_ne!(a, newer);
        assert!(r.texture(a).is_err());
    }
    #[test]
    fn queued_texture_data_survives_unload_and_update_replaces_generation_data() {
        let mut r = Resources::default();
        let image = r.create_image(1, 1, Color::WHITE).unwrap();
        let t = r.create_texture(image).unwrap();
        let retained = r.texture(t).unwrap().data.clone();
        r.unload_texture(t).unwrap();
        assert_eq!(retained.pixels[0], 255);
        assert!(r.texture(t).is_err());
    }
    #[test]
    fn update_and_sampler_validation_preserve_old_queued_snapshot() {
        let mut r = Resources::default();
        let image = r.create_image(2, 2, Color::WHITE).unwrap();
        let texture = r.create_texture(image).unwrap();
        let queued = r.texture(texture).unwrap().data.clone();
        let replacement = r.create_image(2, 2, Color::BLACK).unwrap();
        r.update_texture(texture, replacement).unwrap();
        r.set_filter(texture, Filter::Nearest).unwrap();
        r.set_wrap(texture, Wrap::Mirror).unwrap();
        assert_eq!(queued.pixels[0], 255);
        assert_eq!(r.texture(texture).unwrap().data.pixels[0], 0);
        assert_eq!(r.texture(texture).unwrap().filter, Filter::Nearest);
        assert_eq!(r.texture(texture).unwrap().wrap, Wrap::Mirror);
        let wrong_size = r.create_image(1, 1, Color::WHITE).unwrap();
        assert!(r.update_texture(texture, wrong_size).is_err());
    }
}
