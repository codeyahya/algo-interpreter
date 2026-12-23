//! CPU-side primitive tessellation. Coordinates are logical pixels, origin at top-left.
use crate::Color;

pub const MAX_VERTICES: usize = 1_000_000;
const MAX_SEGMENTS: usize = 256;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Alpha,
    Additive,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScissorRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl ScissorRect {
    pub fn intersect(self, other: Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let r = (self.x + self.width).min(other.x + other.width);
        let b = (self.y + self.height).min(other.y + other.height);
        Self {
            x,
            y,
            width: (r - x).max(0.),
            height: (b - y).max(0.),
        }
    }
    pub fn to_physical(self, scale: f64, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let s = scale.max(0.01);
        let x = (self.x as f64 * s).floor().clamp(0., width as f64) as u32;
        let y = (self.y as f64 * s).floor().clamp(0., height as f64) as u32;
        let r = ((self.x + self.width) as f64 * s)
            .ceil()
            .clamp(x as f64, width as f64) as u32;
        let b = ((self.y + self.height) as f64 * s)
            .ceil()
            .clamp(y as f64, height as f64) as u32;
        (x, y, r - x, b - y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    NonFinite,
    InvalidDimensions,
    TooManyVertices,
    InvalidPolygon,
}

fn vertex(point: [f32; 2], color: Color) -> Vertex {
    Vertex {
        position: point,
        uv: [0., 0.],
        color: color.linear(),
    }
}
fn triangle(out: &mut Vec<Vertex>, a: [f32; 2], b: [f32; 2], c: [f32; 2], color: Color) {
    out.extend([vertex(a, color), vertex(b, color), vertex(c, color)]);
}
fn finite(values: &[f32]) -> bool {
    values.iter().all(|v| v.is_finite())
}
fn segments(rx: f32, ry: f32) -> usize {
    ((rx.max(ry) * 0.7).sqrt() as usize + 12).clamp(12, MAX_SEGMENTS)
}

pub fn rectangle(x: f32, y: f32, w: f32, h: f32, c: Color) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[x, y, w, h]) {
        return Err(GeometryError::NonFinite);
    }
    if w < 0. || h < 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let (a, b, d, e) = ([x, y], [x + w, y], [x + w, y + h], [x, y + h]);
    let mut o = Vec::with_capacity(6);
    triangle(&mut o, a, b, d, c);
    triangle(&mut o, a, d, e, c);
    Ok(o)
}
pub fn line(a: [f32; 2], b: [f32; 2], width: f32, c: Color) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[a[0], a[1], b[0], b[1], width]) {
        return Err(GeometryError::NonFinite);
    }
    if width <= 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len <= f32::EPSILON {
        return rectangle(a[0] - width * 0.5, a[1] - width * 0.5, width, width, c);
    }
    let (nx, ny) = if len <= f32::EPSILON {
        (width * 0.5, 0.)
    } else {
        (-dy / len * width * 0.5, dx / len * width * 0.5)
    };
    let (p, q, r, s) = (
        [a[0] + nx, a[1] + ny],
        [b[0] + nx, b[1] + ny],
        [b[0] - nx, b[1] - ny],
        [a[0] - nx, a[1] - ny],
    );
    let mut o = Vec::with_capacity(6);
    triangle(&mut o, p, q, r, c);
    triangle(&mut o, p, r, s, c);
    Ok(o)
}
pub fn ellipse(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    c: Color,
    outline: bool,
    width: f32,
) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[cx, cy, rx, ry, width]) {
        return Err(GeometryError::NonFinite);
    }
    if rx <= 0. || ry <= 0. || (outline && width <= 0.) {
        return Err(GeometryError::InvalidDimensions);
    }
    let n = segments(rx, ry);
    let mut out = Vec::with_capacity(n * 6);
    let two = std::f32::consts::TAU;
    for i in 0..n {
        let a = two * i as f32 / n as f32;
        let b = two * (i + 1) as f32 / n as f32;
        let p = [cx + rx * a.cos(), cy + ry * a.sin()];
        let q = [cx + rx * b.cos(), cy + ry * b.sin()];
        if outline {
            let ix = (rx - width).max(0.5);
            let iy = (ry - width).max(0.5);
            let ia = [cx + ix * a.cos(), cy + iy * a.sin()];
            let ib = [cx + ix * b.cos(), cy + iy * b.sin()];
            triangle(&mut out, p, q, ib, c);
            triangle(&mut out, p, ib, ia, c);
        } else {
            triangle(&mut out, [cx, cy], p, q, c);
        }
    }
    Ok(out)
}
pub fn rounded_rectangle(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    c: Color,
) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[x, y, w, h, r]) {
        return Err(GeometryError::NonFinite);
    }
    if w <= 0. || h <= 0. || r < 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let r = r.min(w * 0.5).min(h * 0.5);
    if r == 0. {
        return rectangle(x, y, w, h, c);
    }
    let n = (segments(r, r) / 4).clamp(3, 32);
    let centers = [
        [x + w - r, y + r],
        [x + w - r, y + h - r],
        [x + r, y + h - r],
        [x + r, y + r],
    ];
    let starts = [
        -std::f32::consts::FRAC_PI_2,
        0.,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
    ];
    let mut points = Vec::with_capacity(n * 4);
    for (center, start) in centers.into_iter().zip(starts) {
        for i in 0..n {
            let a = start + std::f32::consts::FRAC_PI_2 * i as f32 / (n - 1) as f32;
            points.push([center[0] + r * a.cos(), center[1] + r * a.sin()]);
        }
    }
    polygon(&points, c)
}
pub fn gradient_rect(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    a: Color,
    b: Color,
    vertical: bool,
) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[x, y, w, h]) {
        return Err(GeometryError::NonFinite);
    }
    if w < 0. || h < 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let (p0, p1, p2, p3) = ([x, y], [x + w, y], [x + w, y + h], [x, y + h]);
    let mut o = Vec::with_capacity(6);
    let ca = a.linear();
    let cb = b.linear();
    for (p, col) in [
        (p0, if vertical { ca } else { ca }),
        (p1, if vertical { ca } else { cb }),
        (p2, cb),
        (p0, ca),
        (p2, cb),
        (p3, if vertical { cb } else { ca }),
    ] {
        o.push(Vertex {
            position: p,
            uv: [0., 0.],
            color: col,
        });
    }
    Ok(o)
}
pub fn gradient_quad(rect: [f32; 4], colors: [Color; 4]) -> Result<Vec<Vertex>, GeometryError> {
    let [x, y, w, h] = rect;
    if !finite(&rect) {
        return Err(GeometryError::NonFinite);
    }
    if w < 0. || h < 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let p = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    let c = colors.map(Color::linear);
    Ok(vec![
        Vertex {
            position: p[0],
            uv: [0., 0.],
            color: c[0],
        },
        Vertex {
            position: p[1],
            uv: [0., 0.],
            color: c[1],
        },
        Vertex {
            position: p[2],
            uv: [0., 0.],
            color: c[2],
        },
        Vertex {
            position: p[0],
            uv: [0., 0.],
            color: c[0],
        },
        Vertex {
            position: p[2],
            uv: [0., 0.],
            color: c[2],
        },
        Vertex {
            position: p[3],
            uv: [0., 0.],
            color: c[3],
        },
    ])
}
pub fn circle_gradient(
    cx: f32,
    cy: f32,
    r: f32,
    center: Color,
    edge: Color,
) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[cx, cy, r]) {
        return Err(GeometryError::NonFinite);
    }
    if r <= 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let n = segments(r, r);
    let mut out = Vec::with_capacity(n * 3);
    let cc = center.linear();
    let ec = edge.linear();
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let b = std::f32::consts::TAU * (i + 1) as f32 / n as f32;
        out.extend([
            Vertex {
                position: [cx, cy],
                uv: [0., 0.],
                color: cc,
            },
            Vertex {
                position: [cx + r * a.cos(), cy + r * a.sin()],
                uv: [0., 0.],
                color: ec,
            },
            Vertex {
                position: [cx + r * b.cos(), cy + r * b.sin()],
                uv: [0., 0.],
                color: ec,
            },
        ]);
    }
    Ok(out)
}
pub fn textured_quad(
    texture_size: [u32; 2],
    source: [f32; 4],
    destination: [f32; 4],
    origin: [f32; 2],
    rotation: f32,
    tint: Color,
) -> Result<Vec<Vertex>, GeometryError> {
    if texture_size[0] == 0
        || texture_size[1] == 0
        || !texture_size.into_iter().all(|n| n > 0)
        || !source
            .into_iter()
            .chain(destination)
            .chain(origin)
            .chain([rotation])
            .all(f32::is_finite)
    {
        return Err(GeometryError::NonFinite);
    }
    let [sx, sy, sw, sh] = source;
    let [dx, dy, dw, dh] = destination;
    if sw == 0. || sh == 0. || dw < 0. || dh < 0. {
        return Err(GeometryError::InvalidDimensions);
    }
    let (min_x, max_x) = (sx.min(sx + sw), sx.max(sx + sw));
    let (min_y, max_y) = (sy.min(sy + sh), sy.max(sy + sh));
    if min_x < 0. || min_y < 0. || max_x > texture_size[0] as f32 || max_y > texture_size[1] as f32
    {
        return Err(GeometryError::InvalidDimensions);
    }
    let tx0 = (sx + 0.5 * sw.signum()) / texture_size[0] as f32;
    let tx1 = (sx + sw - 0.5 * sw.signum()) / texture_size[0] as f32;
    let ty0 = (sy + 0.5 * sh.signum()) / texture_size[1] as f32;
    let ty1 = (sy + sh - 0.5 * sh.signum()) / texture_size[1] as f32;
    let angle = rotation.to_radians();
    let (sin, cos) = angle.sin_cos();
    let point = |x: f32, y: f32| {
        let lx = x - origin[0];
        let ly = y - origin[1];
        [
            dx + origin[0] + lx * cos - ly * sin,
            dy + origin[1] + lx * sin + ly * cos,
        ]
    };
    let p = [point(0., 0.), point(dw, 0.), point(dw, dh), point(0., dh)];
    let uv = [[tx0, ty0], [tx1, ty0], [tx1, ty1], [tx0, ty1]];
    let c = tint.linear();
    let mut out = Vec::with_capacity(6);
    for idx in [0, 1, 2, 0, 2, 3] {
        out.push(Vertex {
            position: p[idx],
            uv: uv[idx],
            color: c,
        });
    }
    Ok(out)
}
pub fn triangle_fill(
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    color: Color,
) -> Result<Vec<Vertex>, GeometryError> {
    if !finite(&[a[0], a[1], b[0], b[1], c[0], c[1]]) {
        return Err(GeometryError::NonFinite);
    }
    if ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() <= f32::EPSILON {
        return Ok(Vec::new());
    }
    let mut o = Vec::with_capacity(3);
    triangle(&mut o, a, b, c, color);
    Ok(o)
}
/// Ear clipping for simple (non-self-intersecting) polygons, in either winding order.
pub fn polygon(points: &[[f32; 2]], color: Color) -> Result<Vec<Vertex>, GeometryError> {
    if points.len() < 3 || points.len() > 2048 {
        return Err(GeometryError::InvalidPolygon);
    }
    if points.iter().flatten().any(|p| !p.is_finite()) {
        return Err(GeometryError::NonFinite);
    }
    for i in 0..points.len() {
        let i2 = (i + 1) % points.len();
        for j in (i + 1)..points.len() {
            let j2 = (j + 1) % points.len();
            if i == j || i2 == j || j2 == i {
                continue;
            }
            if segments_intersect(points[i], points[i2], points[j], points[j2]) {
                return Err(GeometryError::InvalidPolygon);
            }
        }
    }
    let mut area = 0.;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a[0] * b[1] - b[0] * a[1];
    }
    if area.abs() <= f32::EPSILON {
        return Err(GeometryError::InvalidPolygon);
    }
    let sign = area.signum();
    let mut ids: Vec<usize> = (0..points.len()).collect();
    let mut out = Vec::with_capacity((points.len() - 2) * 3);
    let mut attempts = 0;
    while ids.len() > 3 && attempts < points.len() * points.len() {
        let mut found = false;
        for i in 0..ids.len() {
            let ai = ids[(i + ids.len() - 1) % ids.len()];
            let bi = ids[i];
            let ci = ids[(i + 1) % ids.len()];
            let a = points[ai];
            let b = points[bi];
            let c = points[ci];
            let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
            if cross * sign <= 1e-6 {
                continue;
            }
            let inside = ids
                .iter()
                .copied()
                .filter(|j| *j != ai && *j != bi && *j != ci)
                .any(|j| point_in_triangle(points[j], a, b, c, sign));
            if inside {
                continue;
            }
            triangle(&mut out, a, b, c, color);
            ids.remove(i);
            found = true;
            break;
        }
        if !found {
            return Err(GeometryError::InvalidPolygon);
        }
        attempts += 1;
    }
    if ids.len() != 3 {
        return Err(GeometryError::InvalidPolygon);
    }
    triangle(
        &mut out,
        points[ids[0]],
        points[ids[1]],
        points[ids[2]],
        color,
    );
    Ok(out)
}
fn point_in_triangle(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2], s: f32) -> bool {
    let cross = |u: [f32; 2], v: [f32; 2], w: [f32; 2]| {
        (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
    };
    cross(a, b, p) * s >= -1e-6 && cross(b, c, p) * s >= -1e-6 && cross(c, a, p) * s >= -1e-6
}
fn segments_intersect(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let orient = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let ab_c = orient(a, b, c);
    let ab_d = orient(a, b, d);
    let cd_a = orient(c, d, a);
    let cd_b = orient(c, d, b);
    let on = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        r[0] >= p[0].min(q[0]) - 1e-6
            && r[0] <= p[0].max(q[0]) + 1e-6
            && r[1] >= p[1].min(q[1]) - 1e-6
            && r[1] <= p[1].max(q[1]) + 1e-6
    };
    (ab_c * ab_d < 0. && cd_a * cd_b < 0.)
        || (ab_c.abs() <= 1e-6 && on(a, b, c))
        || (ab_d.abs() <= 1e-6 && on(a, b, d))
        || (cd_a.abs() <= 1e-6 && on(c, d, a))
        || (cd_b.abs() <= 1e-6 && on(c, d, b))
}
pub fn polyline(
    points: &[[f32; 2]],
    width: f32,
    color: Color,
) -> Result<Vec<Vertex>, GeometryError> {
    if points.len() < 2 {
        return Err(GeometryError::InvalidPolygon);
    }
    if points.len() > MAX_VERTICES / 6 {
        return Err(GeometryError::TooManyVertices);
    }
    let mut out = Vec::with_capacity((points.len() - 1) * 6);
    for pair in points.windows(2) {
        out.extend(line(pair[0], pair[1], width, color)?)
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rectangle_and_line_emit_triangles_and_thickness() {
        assert_eq!(rectangle(0., 0., 10., 5., Color::WHITE).unwrap().len(), 6);
        let v = line([0., 0.], [10., 0.], 4., Color::WHITE).unwrap();
        assert_eq!(v.len(), 6);
        assert_eq!(v[0].position[1] - v[5].position[1], 4.);
    }
    #[test]
    fn circle_and_ellipse_are_tessellated_and_validated() {
        assert!(
            ellipse(0., 0., 10., 10., Color::WHITE, false, 1.)
                .unwrap()
                .len()
                >= 36
        );
        assert_eq!(
            ellipse(0., 0., 20., 5., Color::WHITE, true, 1.)
                .unwrap()
                .len()
                % 3,
            0
        );
        assert!(ellipse(0., 0., 0., 3., Color::WHITE, false, 1.).is_err());
    }
    #[test]
    fn concave_polygon_triangulates_and_invalid_inputs_fail() {
        let p = [[0., 0.], [4., 0.], [4., 4.], [2., 2.], [0., 4.]];
        assert_eq!(polygon(&p, Color::WHITE).unwrap().len(), 9);
        assert!(polygon(&[[0., 0.], [2., 2.], [0., 2.], [2., 0.]], Color::WHITE).is_err());
        assert!(polygon(&[[0., 0.], [1., 0.]], Color::WHITE).is_err());
    }
    #[test]
    fn gradient_interpolates_endpoints() {
        let v = gradient_rect(0., 0., 2., 2., Color::BLACK, Color::WHITE, false).unwrap();
        assert_eq!(v[0].color, [0., 0., 0., 1.]);
        assert_eq!(v[1].color, [1., 1., 1., 1.]);
    }
    #[test]
    fn triangle_and_alpha_are_stored_as_rgba() {
        let color = Color::rgba(10, 20, 30, 128);
        let t = triangle_fill([0., 0.], [4., 0.], [0., 4.], color).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!(
            t[0].color,
            [10. / 255., 20. / 255., 30. / 255., 128. / 255.]
        );
    }
    #[test]
    fn texture_uvs_rotation_destination_and_tint_are_consistent() {
        let c = Color::rgba(128, 255, 64, 128);
        let v = textured_quad(
            [16, 8],
            [4., 2., 4., 2.],
            [10., 20., 8., 4.],
            [4., 2.],
            90.,
            c,
        )
        .unwrap();
        assert_eq!(v.len(), 6);
        assert_eq!(v[0].position, [16., 18.]);
        assert!((v[0].uv[0] - 4.5 / 16.).abs() < 1e-6);
        assert_eq!(v[0].color, c.linear());
        assert_eq!(v[0].uv, v[3].uv);
        assert!(
            textured_quad(
                [16, 8],
                [15., 0., 4., 2.],
                [0., 0., 4., 2.],
                [0., 0.],
                0.,
                c
            )
            .is_err()
        );
    }
    #[test]
    fn nested_scissors_intersect_and_scale_to_clamped_physical_bounds() {
        let a = ScissorRect {
            x: 10.,
            y: 8.,
            width: 30.,
            height: 20.,
        };
        let b = ScissorRect {
            x: 20.,
            y: 0.,
            width: 30.,
            height: 18.,
        };
        let i = a.intersect(b);
        assert_eq!(
            i,
            ScissorRect {
                x: 20.,
                y: 8.,
                width: 20.,
                height: 10.
            }
        );
        assert_eq!(i.to_physical(2., 80, 40), (40, 16, 40, 20));
        assert_eq!(
            ScissorRect {
                x: -5.,
                y: -2.,
                width: 20.,
                height: 12.
            }
            .to_physical(2., 80, 40),
            (0, 0, 30, 20)
        );
    }
    #[test]
    fn zero_length_line_is_a_visible_square() {
        assert_eq!(line([3., 4.], [3., 4.], 6., Color::WHITE).unwrap().len(), 6);
    }
}
