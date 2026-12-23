use glam::Vec2;

pub fn vector(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
pub fn normalize(v: Vec2) -> Vec2 {
    v.normalize_or_zero()
}
pub fn distance(a: Vec2, b: Vec2) -> f32 {
    a.distance(b)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rectangle {
    pub fn valid(self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|n| n.is_finite())
            && self.width >= 0.
            && self.height >= 0.
    }
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rectangle_intersection_edges_do_not_overlap() {
        let a = Rectangle {
            x: 0.,
            y: 0.,
            width: 2.,
            height: 2.,
        };
        let b = Rectangle {
            x: 2.,
            y: 0.,
            width: 1.,
            height: 1.,
        };
        assert!(!a.intersects(b));
        assert!(a.valid());
    }
    #[test]
    fn zero_vector_normalizes_safely() {
        assert_eq!(normalize(Vec2::ZERO), Vec2::ZERO);
    }
}
