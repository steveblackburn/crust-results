use std::f64::MAX;
use std::f64::consts::PI;
#[derive(Debug, Clone)]
pub struct SatcCircle {
pub pos: [f64; 2],
pub r: f64,
}
#[derive(Debug, Clone)]
pub struct SatcPolygon {
pub pos: [f64; 2],
pub num_points: usize,
pub points: Vec<[f64; 2]>,
pub angle: f64,
pub offset: [f64; 2],
pub calc_points: Vec<[f64; 2]>,
pub edges: Vec<[f64; 2]>,
pub normals: Vec<[f64; 2]>,
}
#[derive(Debug, Clone)]
pub struct SatcBox {
pub pos: [f64; 2],
pub w: f64,
pub h: f64,
}
#[derive(Debug, Clone)]
pub struct SatcResponse {
pub overlap: f64,
pub overlap_n: [f64; 2],
pub overlap_v: [f64; 2],
pub a_in_b: bool,
pub b_in_a: bool,
}
pub const SATC_TYPE_NONE: i32 = 0;
pub const SATC_TYPE_CIRCLE: i32 = 1;
pub const SATC_TYPE_POLYGON: i32 = 2;
pub const SATC_TYPE_BOX: i32 = 3;
pub const SATC_LEFT_VORONOI_REGION: i32 = -1;
pub const SATC_MIDDLE_VORONOI_REGION: i32 = 0;
pub const SATC_RIGHT_VORONOI_REGION: i32 = 1;
impl SatcCircle {
pub fn new(pos: [f64; 2], r: f64) -> Self {
SatcCircle { pos, r }
}
}
impl SatcPolygon {
    pub fn new(pos: [f64; 2], points: Vec<[f64; 2]>) -> Self {
        let mut poly = SatcPolygon {
            pos,
            num_points: points.len(),
            points: points.clone(),
            angle: 0.0,
            offset: [0.0, 0.0],
            calc_points: vec![[0.0, 0.0]; points.len()],
            edges: vec![[0.0, 0.0]; points.len()],
            normals: vec![[0.0, 0.0]; points.len()],
        };
        satc_polygon_set_points(&mut poly, points);
        poly
    }
}
fn satc_polygon_recalc(polygon: &mut SatcPolygon) {
    for i in 0..polygon.num_points {
        let mut calc = satc_point_add(&polygon.points[i], &polygon.offset);
        if polygon.angle != 0.0 {
            calc = satc_point_rotate(&calc, polygon.angle);
        }
        polygon.calc_points[i] = calc;
    }
    for i in 0..polygon.num_points {
        let p1 = polygon.calc_points[i];
        let p2 = if i < polygon.num_points - 1 {
            polygon.calc_points[i + 1]
        } else {
            polygon.calc_points[0]
        };
        let edge = satc_point_sub(&p2, &p1);
        polygon.edges[i] = edge;
        let normal = satc_point_perp(&edge);
        polygon.normals[i] = satc_point_normalize(&normal);
    }
}
pub fn satc_polygon_set_points(polygon: &mut SatcPolygon, points: Vec<[f64; 2]>) {
    polygon.num_points = points.len();
    polygon.points = points.clone();
    polygon.calc_points = vec![[0.0, 0.0]; points.len()];
    polygon.edges = vec![[0.0, 0.0]; points.len()];
    polygon.normals = vec![[0.0, 0.0]; points.len()];
    satc_polygon_recalc(polygon);
}
pub fn satc_polygon_create(pos: [f64; 2], points: Vec<[f64; 2]>) -> SatcPolygon {
    SatcPolygon::new(pos, points)
}
impl SatcBox {
    pub fn new(pos: [f64; 2], w: f64, h: f64) -> Self {
        SatcBox { pos, w, h }
    }
}
impl SatcResponse {
    pub fn new() -> Self {
        SatcResponse {
            overlap: std::f64::MAX,
            overlap_n: [0.0, 0.0],
            overlap_v: [0.0, 0.0],
            a_in_b: true,
            b_in_a: true,
        }
    }
}
pub fn satc_box_create(pos: [f64; 2], w: f64, h: f64) -> SatcBox {
    SatcBox::new(pos, w, h)
}
pub fn satc_box_to_polygon(box_: &SatcBox) -> SatcPolygon {
    let w = box_.w;
    let h = box_.h;
    let points = vec![
        [0.0, 0.0],
        [w, 0.0],
        [w, h],
        [0.0, h],
    ];
    SatcPolygon::new(box_.pos, points)
}
pub fn satc_test_polygon_polygon(a: &SatcPolygon, b: &SatcPolygon, response: &mut SatcResponse) -> bool {
    for i in 0..a.num_points {
        if satc_is_separating_axis(&a.pos, &b.pos, a.num_points, &a.calc_points, b.num_points, &b.calc_points, &a.normals[i], response) {
            return false;
        }
    }
    for i in 0..b.num_points {
        if satc_is_separating_axis(&a.pos, &b.pos, a.num_points, &a.calc_points, b.num_points, &b.calc_points, &b.normals[i], response) {
            return false;
        }
    }
    response.overlap_v = satc_point_scale_x(&response.overlap_n, response.overlap);
    true
}
pub fn satc_point_copy(_p: &[f64; 2], q: &[f64; 2]) -> [f64; 2] {
    *q
}
pub fn satc_point_perp(p: &[f64; 2]) -> [f64; 2] {
    [p[1], -p[0]]
}
pub fn satc_point_reverse(p: &[f64; 2]) -> [f64; 2] {
    [-p[0], -p[1]]
}
pub fn satc_point_add(p: &[f64; 2], q: &[f64; 2]) -> [f64; 2] {
    [p[0] + q[0], p[1] + q[1]]
}
pub fn satc_point_sub(p: &[f64; 2], q: &[f64; 2]) -> [f64; 2] {
    [p[0] - q[0], p[1] - q[1]]
}
pub fn satc_point_scale_xy(p: &[f64; 2], x: f64, y: f64) -> [f64; 2] {
    [p[0] * x, p[1] * y]
}
pub fn satc_point_scale_x(p: &[f64; 2], x: f64) -> [f64; 2] {
    [p[0] * x, p[1] * x]
}
pub fn satc_point_create(x: f64, y: f64) -> [f64; 2] {
    [x, y]
}
pub fn satc_point_rotate(p: &[f64; 2], angle: f64) -> [f64; 2] {
    let x = p[0];
    let y = p[1];
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    [x * cos_a - y * sin_a, x * sin_a - y * cos_a]
}
pub fn satc_point_normalize(p: &[f64; 2]) -> [f64; 2] {
    let d = (p[0] * p[0] + p[1] * p[1]).sqrt();
    if d > 0.0 {
        [p[0] / d, p[1] / d]
    } else {
        *p
    }
}
pub fn satc_point_project(p: &[f64; 2], q: &[f64; 2]) -> [f64; 2] {
    let dot = p[0] * q[0] + p[1] * q[1];
    let len2 = q[0] * q[0] + q[1] * q[1];
    let amt = dot / len2;
    [p[0] * amt, p[1] * amt]
}
fn satc_point_dot(p: &[f64; 2], q: &[f64; 2]) -> f64 {
    p[0] * q[0] + p[1] * q[1]
}
fn satc_point_len2(p: &[f64; 2]) -> f64 {
    p[0] * p[0] + p[1] * p[1]
}
pub fn satc_point_reflect(p: &[f64; 2], axis: &[f64; 2]) -> [f64; 2] {
    let x = p[0];
    let y = p[1];
    let proj = satc_point_project(p, axis);
    let scaled = [proj[0] * 2.0, proj[1] * 2.0];
    [scaled[0] - x, scaled[1] - y]
}
pub fn satc_circle_create(pos: [f64; 2], r: f64) -> SatcCircle {
    SatcCircle::new(pos, r)
}
pub fn satc_circle_get_aabb(circle: &SatcCircle) -> SatcPolygon {
    let r = circle.r;
    let corner = [circle.pos[0] - r, circle.pos[1] - r];
    let box_ = SatcBox::new(corner, r * 2.0, r * 2.0);
    satc_box_to_polygon(&box_)
}
pub fn satc_polygon_get_aabb(polygon: &SatcPolygon) -> SatcPolygon {
    let mut x_min = polygon.points[0][0];
    let mut y_min = polygon.points[0][1];
    let mut x_max = x_min;
    let mut y_max = y_min;
    for p in &polygon.points {
        if p[0] < x_min { x_min = p[0]; }
        if p[0] > x_max { x_max = p[0]; }
        if p[1] < y_min { y_min = p[1]; }
        if p[1] > y_max { y_max = p[1]; }
    }
    let corner = [polygon.pos[0] + x_min, polygon.pos[1] + y_min];
    let box_ = SatcBox::new(corner, x_max - x_min, y_max - y_min);
    satc_box_to_polygon(&box_)
}
pub fn satc_polygon_get_centroid(polygon: &SatcPolygon) -> [f64; 2] {
    let points = &polygon.calc_points;
    let len = polygon.calc_points.len();
    let mut cx = 0.0;
    let mut cy = 0.0;
    let mut ar = 0.0;
    for i in 0..len {
        let p1 = points[i];
        let p2 = if i == len - 1 { points[0] } else { points[i + 1] };
        let a = p1[0] * p2[1] - p2[0] * p1[1];
        cx += (p1[0] + p2[0]) * a;
        cy += (p1[1] + p2[1]) * a;
        ar += a;
    }
    let ar3 = ar * 3.0;
    if ar3 == 0.0 {
        [0.0, 0.0]
    } else {
        [cx / ar3, cy / ar3]
    }
}
pub fn satc_response_create() -> SatcResponse {
    SatcResponse::new()
}
pub fn satc_flatten_points_on(_len: usize, points: &[[f64; 2]], normal: &[f64; 2], result: &mut [f64; 2]) {
    let mut min = std::f64::MAX;
    let mut max = -std::f64::MAX;
    for p in points {
        let dot = satc_point_dot(p, normal);
        if dot < min { min = dot; }
        if dot > max { max = dot; }
    }
    result[0] = min;
    result[1] = max;
}
pub fn satc_is_separating_axis(
    a_pos: &[f64; 2],
    b_pos: &[f64; 2],
    _a_len: usize,
    a_points: &[[f64; 2]],
    _b_len: usize,
    b_points: &[[f64; 2]],
    axis: &[f64; 2],
    response: &mut SatcResponse,
) -> bool {
    let offset_v = satc_point_sub(b_pos, a_pos);
    let projected_offset = satc_point_dot(&offset_v, axis);
    let mut range_a = [0.0, 0.0];
    let mut range_b = [0.0, 0.0];
    satc_flatten_points_on(a_points.len(), a_points, axis, &mut range_a);
    satc_flatten_points_on(b_points.len(), b_points, axis, &mut range_b);
    range_b[0] += projected_offset;
    range_b[1] += projected_offset;

    if range_a[0] > range_b[1] || range_b[0] > range_a[1] {
        return true;
    }

    let mut overlap = 0.0;
    if range_a[0] < range_b[0] {
        response.a_in_b = false;
        if range_a[1] < range_b[1] {
            overlap = range_a[1] - range_b[1];
            response.b_in_a = false;
        } else {
            let option_1 = range_a[1] - range_b[0];
            let option_2 = range_b[1] - range_a[0];
            overlap = if option_1 < option_2 { option_1 } else { -option_2 };
        }
    } else {
        response.b_in_a = false;
        if range_a[1] > range_b[1] {
            overlap = range_a[0] - range_b[1];
            response.a_in_b = false;
        } else {
            let option_1 = range_a[1] - range_b[0];
            let option_2 = range_b[1] - range_a[0];
            overlap = if option_1 < option_2 { option_1 } else { -option_2 };
        }
    }

    let abs_overlap = overlap.abs();
    if abs_overlap < response.overlap {
        response.overlap = abs_overlap;
        response.overlap_n = *axis;
        if overlap < 0.0 {
            response.overlap_n = satc_point_reverse(&response.overlap_n);
        }
    }

    false
}
pub fn satc_voronoi_region(line: &[f64; 2], point: &[f64; 2]) -> i32 {
    let len_2 = satc_point_len2(line);
    let dp = satc_point_dot(point, line);
    if dp < 0.0 {
        SATC_LEFT_VORONOI_REGION
    } else if dp > len_2 {
        SATC_RIGHT_VORONOI_REGION
    } else {
        SATC_MIDDLE_VORONOI_REGION
    }
}
pub fn satc_point_in_circle(point: &[f64; 2], circle: &SatcCircle) -> bool {
    let diff = satc_point_sub(point, &circle.pos);
    satc_point_len2(&diff) <= circle.r * circle.r
}
pub fn satc_point_in_polygon(point: &[f64; 2], polygon: &SatcPolygon) -> bool {
    let test_point_poly = satc_box_to_polygon(&SatcBox::new(*point, 0.000001, 0.000001));
    let mut response = SatcResponse::new();
    let collided = satc_test_polygon_polygon(&test_point_poly, polygon, &mut response);
    collided && response.a_in_b
}
pub fn satc_test_circle_circle(a: &SatcCircle, b: &SatcCircle, response: &mut SatcResponse) -> bool {
    let diff = satc_point_sub(&b.pos, &a.pos);
    let total_radius = a.r + b.r;
    let distance_sq = satc_point_len2(&diff);
    if distance_sq > total_radius * total_radius {
        return false;
    }
    let distance = distance_sq.sqrt();
    response.overlap = total_radius - distance;
    let norm_diff = satc_point_normalize(&diff);
    response.overlap_n = norm_diff;
    response.overlap_v = satc_point_scale_x(&norm_diff, response.overlap);
    response.a_in_b = (a.r <= b.r) && (distance <= b.r - a.r);
    response.b_in_a = (b.r <= a.r) && (distance <= a.r - b.r);
    true
}
pub fn satc_test_polygon_circle(polygon: &SatcPolygon, circle: &SatcCircle, response: &mut SatcResponse) -> bool {
    let circle_pos = satc_point_sub(&circle.pos, &polygon.pos);
    let radius = circle.r;
    let radius2 = radius * radius;
    let points = &polygon.calc_points;
    let len = points.len();
    
    for i in 0..len {
        let next = if i == len - 1 { 0 } else { i + 1 };
        let prev = if i == 0 { len - 1 } else { i - 1 };
        let mut overlap = 0.0;
        let mut overlap_n_opt: Option<[f64; 2]> = None;

        let edge = polygon.edges[i];
        let point = satc_point_sub(&circle_pos, &points[i]);

        if satc_point_len2(&point) > radius2 {
            response.a_in_b = false;
        }

        let region = satc_voronoi_region(&edge, &point);
        if region == SATC_LEFT_VORONOI_REGION {
            let prev_edge = polygon.edges[prev];
            let point2 = satc_point_sub(&circle_pos, &points[prev]);
            let region2 = satc_voronoi_region(&prev_edge, &point2);
            if region2 == SATC_RIGHT_VORONOI_REGION {
                let dist = satc_point_len2(&point).sqrt();
                if dist > radius {
                    return false;
                } else {
                    response.b_in_a = false;
                    overlap_n_opt = Some(satc_point_normalize(&point));
                    overlap = radius - dist;
                }
            }
        } else if region == SATC_RIGHT_VORONOI_REGION {
            let next_edge = polygon.edges[next];
            let point_next = satc_point_sub(&circle_pos, &points[next]);
            let region_next = satc_voronoi_region(&next_edge, &point_next);
            if region_next == SATC_LEFT_VORONOI_REGION {
                let dist = satc_point_len2(&point_next).sqrt();
                if dist > radius {
                    return false;
                } else {
                    response.b_in_a = false;
                    overlap_n_opt = Some(satc_point_normalize(&point_next));
                    overlap = radius - dist;
                }
            }
        } else {
            let mut normal = satc_point_perp(&edge);
            normal = satc_point_normalize(&normal);
            let dist = satc_point_dot(&point, &normal);
            if dist > 0.0 && dist.abs() > radius {
                return false;
            } else {
                overlap_n_opt = Some(normal);
                overlap = radius - dist;
                if dist >= 0.0 || overlap < 2.0 * radius {
                    response.b_in_a = false;
                }
            }
        }

        if let Some(n) = overlap_n_opt {
            if overlap.abs() < response.overlap.abs() {
                response.overlap = overlap;
                response.overlap_n = n;
            }
        }
    }

    response.overlap_v = satc_point_scale_x(&response.overlap_n, response.overlap);
    true
}
pub fn satc_test_circle_polygon(circle: &SatcCircle, polygon: &SatcPolygon, response: &mut SatcResponse) -> bool {
    let result = satc_test_polygon_circle(polygon, circle, response);
    if result {
        response.overlap_n = satc_point_reverse(&response.overlap_n);
        response.overlap_v = satc_point_reverse(&response.overlap_v);
        let a_in_b = response.a_in_b;
        response.a_in_b = response.b_in_a;
        response.b_in_a = a_in_b;
    }
    result
}