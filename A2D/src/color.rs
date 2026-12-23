use crate::A2DError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const RED: Self = Self::rgb(255, 0, 0);
    pub const GREEN: Self = Self::rgb(0, 255, 0);
    pub const BLUE: Self = Self::rgb(0, 0, 255);
    pub const YELLOW: Self = Self::rgb(255, 255, 0);
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 255)
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    pub fn from_values(values: [f64; 4]) -> Result<Self, A2DError> {
        let mut out = [0; 4];
        for (i, v) in values.into_iter().enumerate() {
            if !v.is_finite() || !(0.0..=255.0).contains(&v) {
                return Err(A2DError::InvalidColor(v));
            }
            out[i] = v as u8;
        }
        Ok(Self::rgba(out[0], out[1], out[2], out[3]))
    }
    pub fn linear(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_rgba_and_converts() {
        assert_eq!(
            Color::from_values([1., 2., 3., 4.]).unwrap(),
            Color::rgba(1, 2, 3, 4)
        );
        assert!(Color::from_values([256., 0., 0., 255.]).is_err());
        assert!(Color::from_values([f64::NAN, 0., 0., 255.]).is_err());
    }
}
