//! Ordered, optional post-processing effect configuration.
use crate::images::Table;

const EFFECT_KIND: u8 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Grayscale,
    Invert,
    BrightnessContrast,
    ColorAdjust,
    Blur,
    Vignette,
}

impl EffectKind {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "grayscale" => Some(Self::Grayscale),
            "invert" => Some(Self::Invert),
            "brightnesscontrast" | "brightness_contrast" => Some(Self::BrightnessContrast),
            "coloradjust" | "color_adjust" => Some(Self::ColorAdjust),
            "blur" => Some(Self::Blur),
            "vignette" => Some(Self::Vignette),
            _ => None,
        }
    }
    fn code(self) -> f32 {
        match self {
            Self::Grayscale => 0.,
            Self::Invert => 1.,
            Self::BrightnessContrast => 2.,
            Self::ColorAdjust => 3.,
            Self::Blur => 4.,
            Self::Vignette => 5.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectSnapshot {
    pub id: i64,
    pub kind: EffectKind,
    pub parameters: [f32; 4],
}

#[derive(Debug, Clone, Copy)]
struct Effect {
    kind: EffectKind,
    parameters: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostError {
    NotInitialized,
    InvalidHandle,
    InvalidEffect,
    InvalidParameter,
    NonFiniteValue,
}

#[derive(Debug)]
pub struct PostProcessingStore {
    initialized: bool,
    enabled: bool,
    items: Table<Effect>,
    order: Vec<i64>,
}

impl Default for PostProcessingStore {
    fn default() -> Self {
        Self {
            initialized: false,
            enabled: false,
            items: Table::new(EFFECT_KIND),
            order: Vec::new(),
        }
    }
}

impl PostProcessingStore {
    pub fn initialize(&mut self) {
        self.initialized = true;
        self.enabled = true;
    }
    pub fn close(&mut self) {
        for id in self.items.live_ids() {
            self.items.remove(id);
        }
        self.order.clear();
        self.initialized = false;
        self.enabled = false;
    }
    pub fn set_enabled(&mut self, enabled: bool) -> Result<(), PostError> {
        if !self.initialized {
            return Err(PostError::NotInitialized);
        }
        self.enabled = enabled;
        Ok(())
    }
    pub fn enabled(&self) -> bool {
        self.initialized && self.enabled
    }
    pub fn initialized(&self) -> bool {
        self.initialized
    }
    pub fn add(&mut self, kind: EffectKind) -> Result<i64, PostError> {
        if !self.initialized {
            return Err(PostError::NotInitialized);
        }
        let id = self.items.insert(Effect {
            kind,
            parameters: defaults(kind),
        });
        self.order.push(id);
        Ok(id)
    }
    pub fn remove(&mut self, id: i64) -> Result<(), PostError> {
        self.items.remove(id).ok_or(PostError::InvalidHandle)?;
        self.order.retain(|existing| *existing != id);
        Ok(())
    }
    pub fn clear(&mut self) {
        for id in self.items.live_ids() {
            self.items.remove(id);
        }
        self.order.clear();
    }
    pub fn set_parameter(&mut self, id: i64, slot: i64, value: f32) -> Result<(), PostError> {
        if !value.is_finite() {
            return Err(PostError::NonFiniteValue);
        }
        let slot = usize::try_from(slot)
            .ok()
            .filter(|v| *v < 4)
            .ok_or(PostError::InvalidParameter)?;
        let effect = self.items.get_mut(id).ok_or(PostError::InvalidHandle)?;
        let range = match (effect.kind, slot) {
            (EffectKind::BrightnessContrast, 0) => -1.0..=1.0,
            (EffectKind::BrightnessContrast, 1) => 0.0..=2.0,
            (EffectKind::ColorAdjust, 0) => 0.0..=2.0,
            (EffectKind::Blur, 0) => 0.0..=8.0,
            (EffectKind::Vignette, 0 | 1) => 0.0..=1.0,
            _ => return Err(PostError::InvalidParameter),
        };
        if !range.contains(&value) {
            return Err(PostError::InvalidParameter);
        }
        effect.parameters[slot] = value;
        Ok(())
    }
    pub fn snapshots(&self) -> Vec<EffectSnapshot> {
        self.order
            .iter()
            .filter_map(|id| {
                self.items.get(*id).map(|effect| EffectSnapshot {
                    id: *id,
                    kind: effect.kind,
                    parameters: effect.parameters,
                })
            })
            .collect()
    }
    pub fn is_valid(&self, id: i64) -> bool {
        self.items.get(id).is_some()
    }
}

fn defaults(kind: EffectKind) -> [f32; 4] {
    match kind {
        EffectKind::BrightnessContrast => [0., 1., 0., 0.],
        EffectKind::ColorAdjust => [1., 0., 0., 0.],
        EffectKind::Blur => [1., 0., 0., 0.],
        EffectKind::Vignette => [0.7, 0.45, 0., 0.],
        _ => [0.; 4],
    }
}

impl EffectSnapshot {
    pub fn uniform(self) -> [[f32; 4]; 16] {
        let mut values = [[0.; 4]; 16];
        values[0] = [
            self.kind.code(),
            self.parameters[0],
            self.parameters[1],
            self.parameters[2],
        ];
        values[1][0] = self.parameters[3];
        values
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_ordered_effects_validate_parameters_and_stale_handles() {
        let mut store = PostProcessingStore::default();
        assert_eq!(
            store.add(EffectKind::Invert),
            Err(PostError::NotInitialized)
        );
        store.initialize();
        let gray = store.add(EffectKind::Grayscale).unwrap();
        let blur = store.add(EffectKind::Blur).unwrap();
        assert_eq!(
            store.snapshots().iter().map(|e| e.id).collect::<Vec<_>>(),
            [gray, blur]
        );
        store.set_parameter(blur, 0, 4.).unwrap();
        assert_eq!(
            store.set_parameter(gray, 0, 1.),
            Err(PostError::InvalidParameter)
        );
        assert_eq!(
            store.set_parameter(blur, 0, f32::NAN),
            Err(PostError::NonFiniteValue)
        );
        store.remove(gray).unwrap();
        assert_eq!(store.remove(gray), Err(PostError::InvalidHandle));
        store.set_enabled(false).unwrap();
        assert!(!store.enabled());
        store.close();
        assert!(!store.initialized());
        assert!(!store.is_valid(blur));
        store.initialize();
        let replacement = store.add(EffectKind::Invert).unwrap();
        assert_ne!(replacement, blur);
    }
}
