//! Unicode shaping, layout, rasterization and cached text textures.
use crate::images::{Filter, Table, TextureData, TextureResource, Wrap};
use cosmic_text::{
    Align, Attrs, Buffer, Color as GlyphColor, Family, FontSystem, Metrics, Shaping, SwashCache,
    Wrap as TextWrap,
};
use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    sync::Arc,
};

const MAX_TEXT_PIXELS: u64 = 16 * 1024 * 1024;
const MAX_CACHED_TEXTS: usize = 128;
const MAX_CACHED_TEXT_PIXELS: u64 = 16 * 1024 * 1024;
const MAX_SINGLE_CACHED_TEXT_PIXELS: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    InvalidHandle,
    InvalidFont,
    UnsupportedFormat,
    Io(String),
    InvalidLayout,
    TooLarge,
}

#[derive(Debug, Clone)]
struct FontResource {
    family: String,
    face_ids: Vec<cosmic_text::fontdb::ID>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TextKey {
    font: i64,
    text: String,
    size: u32,
    spacing: u32,
    line_height: u32,
    wrap_width: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct TextRaster {
    pub texture: Option<TextureResource>,
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug)]
struct GlyphRect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    color: GlyphColor,
}

#[derive(Debug)]
pub struct FontStore {
    fonts: Table<FontResource>,
    font_system: Option<FontSystem>,
    swash_cache: SwashCache,
    default_font: Option<i64>,
    cache: HashMap<TextKey, TextRaster>,
    cache_order: VecDeque<TextKey>,
    cached_pixels: u64,
}

impl Default for FontStore {
    fn default() -> Self {
        Self {
            fonts: Table::new(2),
            font_system: None,
            swash_cache: SwashCache::new(),
            default_font: None,
            cache: HashMap::new(),
            cache_order: VecDeque::new(),
            cached_pixels: 0,
        }
    }
}

impl FontStore {
    fn clear_text_cache(&mut self) {
        self.cache.clear();
        self.cache_order.clear();
        self.cached_pixels = 0;
    }

    fn font_system(&mut self) -> &mut FontSystem {
        self.font_system.get_or_insert_with(FontSystem::new)
    }

    pub fn load(&mut self, path: &Path) -> Result<i64, FontError> {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default();
        if !extension.eq_ignore_ascii_case("ttf") && !extension.eq_ignore_ascii_case("otf") {
            return Err(FontError::UnsupportedFormat);
        }
        let canonical =
            std::fs::canonicalize(path).map_err(|error| FontError::Io(error.to_string()))?;
        let system = self.font_system();
        system
            .db_mut()
            .load_font_file(&canonical)
            .map_err(|error| FontError::Io(error.to_string()))?;
        let matching = system
            .db()
            .faces()
            .filter(|face| match &face.source {
                cosmic_text::fontdb::Source::File(source) => source == &canonical,
                cosmic_text::fontdb::Source::SharedFile(source, _) => source == &canonical,
                cosmic_text::fontdb::Source::Binary(_) => false,
            })
            .map(|face| {
                (
                    face.id,
                    face.families.first().map(|family| family.0.clone()),
                )
            })
            .collect::<Vec<_>>();
        let Some(family) = matching.iter().find_map(|(_, family)| family.clone()) else {
            return Err(FontError::InvalidFont);
        };
        let face_ids = matching.into_iter().map(|(id, _)| id).collect();
        let handle = self.fonts.insert(FontResource { family, face_ids });
        self.clear_text_cache();
        Ok(handle)
    }

    pub fn unload(&mut self, handle: i64) -> Result<(), FontError> {
        let font = self.fonts.remove(handle).ok_or(FontError::InvalidHandle)?;
        if self.default_font == Some(handle) {
            self.default_font = None;
        }
        if let Some(system) = &mut self.font_system {
            for face in font.face_ids {
                system.db_mut().remove_face(face);
            }
        }
        self.clear_text_cache();
        Ok(())
    }

    pub fn set_default(&mut self, handle: i64) -> Result<(), FontError> {
        self.fonts.get(handle).ok_or(FontError::InvalidHandle)?;
        self.default_font = Some(handle);
        self.clear_text_cache();
        Ok(())
    }

    fn family(&self, handle: Option<i64>) -> Result<(i64, Option<String>), FontError> {
        let selected = handle.or(self.default_font);
        match selected {
            Some(id) => Ok((
                id,
                Some(
                    self.fonts
                        .get(id)
                        .ok_or(FontError::InvalidHandle)?
                        .family
                        .clone(),
                ),
            )),
            None => Ok((0, None)),
        }
    }

    pub fn layout(
        &mut self,
        identity: &mut u64,
        handle: Option<i64>,
        text: &str,
        size: f32,
        spacing: f32,
        line_spacing: f32,
        wrap_width: Option<f32>,
    ) -> Result<TextRaster, FontError> {
        if !size.is_finite()
            || size <= 0.0
            || size > 4096.0
            || !spacing.is_finite()
            || spacing.abs() > 16_384.0
            || !line_spacing.is_finite()
            || line_spacing.abs() > 16_384.0
            || wrap_width
                .is_some_and(|width| !width.is_finite() || width <= 0.0 || width > 1_000_000.0)
        {
            return Err(FontError::InvalidLayout);
        }
        let line_height = size + line_spacing;
        if !line_height.is_finite() || line_height <= 0.0 || line_height > 16_384.0 {
            return Err(FontError::InvalidLayout);
        }
        let (font_id, family) = self.family(handle)?;
        let key = TextKey {
            font: font_id,
            text: text.to_owned(),
            size: size.to_bits(),
            spacing: spacing.to_bits(),
            line_height: line_height.to_bits(),
            wrap_width: wrap_width.map(f32::to_bits),
        };
        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached.clone());
        }
        if text.is_empty() {
            return Ok(TextRaster {
                texture: None,
                offset_x: 0.0,
                offset_y: 0.0,
                width: 0.0,
                height: 0.0,
            });
        }

        let metrics = Metrics::new(size, line_height);
        if self.font_system.is_none() {
            self.font_system = Some(FontSystem::new());
        }
        let Some(font_system) = self.font_system.as_mut() else {
            return Err(FontError::InvalidFont);
        };
        let mut buffer = Buffer::new(font_system, metrics);
        buffer.set_size(wrap_width, None);
        buffer.set_wrap(if wrap_width.is_some() {
            TextWrap::WordOrGlyph
        } else {
            TextWrap::None
        });
        let attrs = match family.as_deref() {
            Some(family) => Attrs::new()
                .family(Family::Name(family))
                .letter_spacing(spacing / size),
            None => Attrs::new()
                .family(Family::SansSerif)
                .letter_spacing(spacing / size),
        };
        buffer.set_text(text, &attrs, Shaping::Advanced, Some(Align::Left));
        buffer.shape_until_scroll(font_system, false);
        let mut width = 0.0f32;
        let mut height = 0.0f32;
        for run in buffer.layout_runs() {
            width = width.max(run.line_w);
            height = height.max(run.line_top + run.line_height);
        }
        if !width.is_finite() || !height.is_finite() {
            return Err(FontError::InvalidLayout);
        }
        if wrap_width.is_some() {
            width = width.min(wrap_width.unwrap_or(width));
        }

        let mut rects = Vec::new();
        let mut bounds = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        let swash_cache = &mut self.swash_cache;
        buffer.draw(
            font_system,
            swash_cache,
            GlyphColor::rgb(255, 255, 255),
            |x, y, w, h, color| {
                if w == 0 || h == 0 {
                    return;
                }
                bounds.0 = bounds.0.min(x);
                bounds.1 = bounds.1.min(y);
                bounds.2 = bounds.2.max(x.saturating_add(w as i32));
                bounds.3 = bounds.3.max(y.saturating_add(h as i32));
                rects.push(GlyphRect {
                    x,
                    y,
                    width: w,
                    height: h,
                    color,
                });
            },
        );
        let texture = if rects.is_empty() {
            None
        } else {
            let pixel_width = u32::try_from(bounds.2.saturating_sub(bounds.0))
                .map_err(|_| FontError::TooLarge)?;
            let pixel_height = u32::try_from(bounds.3.saturating_sub(bounds.1))
                .map_err(|_| FontError::TooLarge)?;
            let pixel_count = pixel_width as u64 * pixel_height as u64;
            if pixel_width == 0 || pixel_height == 0 || pixel_count > MAX_TEXT_PIXELS {
                return Err(FontError::TooLarge);
            }
            let bytes = usize::try_from(pixel_count.checked_mul(4).ok_or(FontError::TooLarge)?)
                .map_err(|_| FontError::TooLarge)?;
            let mut pixels = vec![0; bytes];
            for rect in rects {
                let color = rect.color.as_rgba();
                for row in 0..rect.height {
                    for column in 0..rect.width {
                        let x = (rect.x - bounds.0) as usize + column as usize;
                        let y = (rect.y - bounds.1) as usize + row as usize;
                        let index = (y * pixel_width as usize + x) * 4;
                        let alpha = color[3] as u16;
                        let inverse = 255 - alpha;
                        let old_alpha = pixels[index + 3] as u16;
                        let out_alpha = (alpha + old_alpha * inverse / 255).min(255);
                        if out_alpha != 0 {
                            for channel in 0..3 {
                                let premultiplied = color[channel] as u32 * alpha as u32
                                    + pixels[index + channel] as u32
                                        * old_alpha as u32
                                        * inverse as u32
                                        / 255;
                                pixels[index + channel] = (premultiplied / out_alpha as u32) as u8;
                            }
                        }
                        pixels[index + 3] = out_alpha as u8;
                    }
                }
            }
            *identity = identity.wrapping_add(1).max(1);
            Some(TextureResource {
                data: Arc::new(TextureData {
                    width: pixel_width,
                    height: pixel_height,
                    pixels: Arc::from(pixels),
                    identity: *identity,
                    render_target: false,
                }),
                filter: Filter::Linear,
                wrap: Wrap::Clamp,
                normal_map: None,
                lighting_enabled: true,
                emission: [0.; 4],
                ambient_factor: 1.,
                shadow_casting: false,
            })
        };
        let raster = TextRaster {
            texture,
            offset_x: if bounds.0 == i32::MAX {
                0.0
            } else {
                bounds.0 as f32
            },
            offset_y: if bounds.1 == i32::MAX {
                0.0
            } else {
                bounds.1 as f32
            },
            width,
            height,
        };
        let raster_pixels = raster.texture.as_ref().map_or(0, |texture| {
            texture.data.width as u64 * texture.data.height as u64
        });
        if raster_pixels <= MAX_SINGLE_CACHED_TEXT_PIXELS {
            while self.cache.len() >= MAX_CACHED_TEXTS
                || self.cached_pixels.saturating_add(raster_pixels) > MAX_CACHED_TEXT_PIXELS
            {
                let Some(oldest) = self.cache_order.pop_front() else {
                    break;
                };
                if let Some(removed) = self.cache.remove(&oldest) {
                    self.cached_pixels = self.cached_pixels.saturating_sub(
                        removed.texture.as_ref().map_or(0, |texture| {
                            texture.data.width as u64 * texture.data.height as u64
                        }),
                    );
                }
            }
            self.cache_order.push_back(key.clone());
            self.cached_pixels = self.cached_pixels.saturating_add(raster_pixels);
            self.cache.insert(key, raster.clone());
        }
        Ok(raster)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample_font() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/assets/NotoSans-Regular.ttf")
    }

    fn arabic_font() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/assets/NotoSansArabic.ttf")
    }

    #[test]
    fn font_handles_are_typed_generational_and_default_can_be_unloaded() {
        let mut fonts = FontStore::default();
        let font = fonts.load(&sample_font()).unwrap();
        let image_handle = Table::<()>::new(0).insert(());
        assert!(matches!(
            fonts.set_default(image_handle),
            Err(FontError::InvalidHandle)
        ));
        fonts.load(&arabic_font()).unwrap();
        assert!(fonts.set_default(font).is_ok());
        fonts.unload(font).unwrap();
        assert!(matches!(
            fonts.set_default(font),
            Err(FontError::InvalidHandle)
        ));
        let replacement = fonts.load(&sample_font()).unwrap();
        assert_ne!(font, replacement);
        assert!(
            fonts
                .layout(&mut 1, Some(font), "old", 20.0, 0.0, 0.0, None)
                .is_err()
        );
    }

    #[test]
    fn advanced_layout_shapes_unicode_and_measures_multiline_wrapping() {
        let mut fonts = FontStore::default();
        let font = fonts.load(&sample_font()).unwrap();
        let latin = fonts
            .layout(&mut 1, Some(font), "Café e\u{301}", 24.0, 0.0, 0.0, None)
            .unwrap();
        let arabic = fonts
            .layout(&mut 2, Some(font), "مرحبا بالعالم", 24.0, 0.0, 0.0, None)
            .unwrap();
        let mixed = fonts
            .layout(
                &mut 3,
                Some(font),
                "English — العربية (42)",
                24.0,
                0.0,
                0.0,
                None,
            )
            .unwrap();
        let multiline = fonts
            .layout(
                &mut 4,
                Some(font),
                "First line\nSecond line",
                20.0,
                0.0,
                4.0,
                None,
            )
            .unwrap();
        let wrapped = fonts
            .layout(
                &mut 5,
                Some(font),
                "A short sentence that wraps to multiple lines",
                20.0,
                0.0,
                0.0,
                Some(120.0),
            )
            .unwrap();
        assert!(latin.width > 0.0 && arabic.width > 0.0 && mixed.width > 0.0);
        assert!(multiline.height > 40.0);
        assert!(wrapped.height > 20.0 && wrapped.width <= 120.0);
        assert!(
            arabic.texture.as_ref().is_some_and(|texture| texture
                .data
                .pixels
                .iter()
                .any(|alpha| *alpha > 0))
        );
        let font_system = fonts.font_system();
        let mut bidi = Buffer::new(font_system, Metrics::new(24.0, 28.0));
        bidi.set_text(
            "English (42) — العربية (مرحبا)",
            &Attrs::new(),
            Shaping::Advanced,
            None,
        );
        bidi.shape_until_scroll(font_system, false);
        let lines = bidi.layout_runs().collect::<Vec<_>>();
        assert!(
            lines
                .iter()
                .any(|line| line.glyphs.iter().any(|glyph| glyph.level.is_rtl()))
        );
        assert!(
            lines
                .iter()
                .any(|line| line.glyphs.iter().any(|glyph| glyph.level.is_ltr()))
        );
    }

    #[test]
    fn missing_and_non_font_paths_return_errors() {
        let mut fonts = FontStore::default();
        assert!(matches!(
            fonts.load(Path::new("missing-font.ttf")),
            Err(FontError::Io(_))
        ));
        assert_eq!(
            fonts.load(Path::new("image.png")),
            Err(FontError::UnsupportedFormat)
        );
    }

    #[test]
    fn repeated_text_uses_cached_texture_snapshot() {
        let mut fonts = FontStore::default();
        let font = fonts.load(&sample_font()).unwrap();
        let mut identity = 1;
        let first = fonts
            .layout(&mut identity, Some(font), "cached", 24.0, 0.0, 0.0, None)
            .unwrap();
        let after_first = identity;
        let second = fonts
            .layout(&mut identity, Some(font), "cached", 24.0, 0.0, 0.0, None)
            .unwrap();
        assert_eq!(identity, after_first);
        assert_eq!(
            first.texture.unwrap().data.identity,
            second.texture.unwrap().data.identity
        );
    }
}
