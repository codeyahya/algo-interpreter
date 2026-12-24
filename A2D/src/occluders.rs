//! Alpha-boundary extraction used by optional texture occluders.
use crate::{
    images::TextureResource,
    lighting::{LightingError, MAX_SHADOW_SEGMENTS},
};

/// Extracts exposed, axis-aligned alpha runs. It is bounded to keep CPU work
/// predictable and reduces the result to the shadow shader's segment budget.
pub fn extract_alpha_segments(
    texture: &TextureResource,
    threshold: u8,
) -> Result<Vec<([f32; 2], [f32; 2])>, LightingError> {
    let data = &texture.data;
    if data.render_target
        || data.width == 0
        || data.height == 0
        || data.width as u64 * data.height as u64 > 2_097_152
        || data.pixels.len() != data.width as usize * data.height as usize * 4
    {
        return Err(LightingError::InvalidTexture);
    }
    let w = data.width as i32;
    let h = data.height as i32;
    let opaque = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= w || y >= h {
            return false;
        }
        data.pixels[((y * w + x) * 4 + 3) as usize] >= threshold
    };
    let mut segments = Vec::new();
    for y in 0..h {
        for upper in [true, false] {
            let mut x = 0;
            while x < w {
                if opaque(x, y) && !opaque(x, y + if upper { -1 } else { 1 }) {
                    let start = x;
                    x += 1;
                    while x < w && opaque(x, y) && !opaque(x, y + if upper { -1 } else { 1 }) {
                        x += 1
                    }
                    let edge_y = if upper { y as f32 } else { (y + 1) as f32 };
                    segments.push(([start as f32, edge_y], [x as f32, edge_y]));
                } else {
                    x += 1
                }
            }
        }
    }
    for x in 0..w {
        for left in [true, false] {
            let mut y = 0;
            while y < h {
                if opaque(x, y) && !opaque(x + if left { -1 } else { 1 }, y) {
                    let start = y;
                    y += 1;
                    while y < h && opaque(x, y) && !opaque(x + if left { -1 } else { 1 }, y) {
                        y += 1
                    }
                    let edge_x = if left { x as f32 } else { (x + 1) as f32 };
                    segments.push(([edge_x, start as f32], [edge_x, y as f32]));
                } else {
                    y += 1
                }
            }
        }
    }
    // Merge collinear runs that touch, then retain longer edges if a detailed
    // sprite still exceeds the fixed per-frame shadow budget.
    if segments.len() <= 256 {
        loop {
            let mut merged = false;
            'outer: for i in 0..segments.len() {
                for j in i + 1..segments.len() {
                    let (a, b) = segments[i];
                    let (c, d) = segments[j];
                    if (near(b, c) || near(d, a)) && collinear(a, b, c, d) {
                        segments[i] = (
                            if near(b, c) { a } else { c },
                            if near(b, c) { d } else { b },
                        );
                        segments.remove(j);
                        merged = true;
                        break 'outer;
                    }
                    if (near(a, c) || near(b, d)) && collinear(a, b, c, d) {
                        segments[i] = (
                            if near(a, c) { b } else { a },
                            if near(a, c) { d } else { c },
                        );
                        segments.remove(j);
                        merged = true;
                        break 'outer;
                    }
                }
            }
            if !merged {
                break;
            }
        }
    }
    if segments.len() > MAX_SHADOW_SEGMENTS {
        segments.sort_by(|a, b| length2(*b).total_cmp(&length2(*a)));
        segments.truncate(MAX_SHADOW_SEGMENTS);
    }
    if segments.is_empty() {
        return Err(LightingError::InvalidTexture);
    }
    Ok(segments)
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001
}
fn collinear(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let cross = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    cross(a, b, c).abs() < 0.001 && cross(a, b, d).abs() < 0.001
}
fn length2(s: ([f32; 2], [f32; 2])) -> f32 {
    (s.0[0] - s.1[0]).powi(2) + (s.0[1] - s.1[1]).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        images::TextureData,
        images::{Filter, Wrap},
    };
    use std::sync::Arc;
    #[test]
    fn alpha_edges_follow_transparency_and_threshold() {
        let t = TextureResource {
            data: Arc::new(TextureData {
                width: 3,
                height: 3,
                pixels: Arc::from([
                    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0,
                    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                ]),
                identity: 1,
                render_target: false,
            }),
            filter: Filter::Nearest,
            wrap: Wrap::Clamp,
            normal_map: None,
            lighting_enabled: true,
            emission: [0.; 4],
            ambient_factor: 1.,
            shadow_casting: false,
        };
        let edges = extract_alpha_segments(&t, 10).unwrap();
        assert!(edges.len() >= 4);
        assert!(extract_alpha_segments(&t, 255).unwrap().len() >= 4);
    }
}
