use std::f32::consts::PI;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

#[derive(Clone, Copy, Debug, Default)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    fn scale(self, s: f32) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }

    fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    fn norm(self) -> V3 {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if l < 1e-6 {
            V3::new(0.0, 1.0, 0.0)
        } else {
            self.scale(1.0 / l)
        }
    }

    fn rotate_y(self, s: f32, c: f32) -> V3 {
        V3::new(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }

    fn rotate_x(self, s: f32, c: f32) -> V3 {
        V3::new(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
}

pub struct Sample {
    pub pos: V3,
    pub normal: V3,
}

pub const MODEL_NAMES: [&str; 4] = ["Capsule", "Benzene ring", "DNA helix", "Atom"];

const RAMP: [char; 11] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@', '@'];

/// Braille dot bit for a 2x4 sub-cell grid (col 0..2, row 0..4).
const BRAILLE_BITS: [[u32; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

/// Halftone order of the 8 braille dots: a dot is lit when brightness exceeds
/// `(order + 0.5) / 8`, so dot density encodes shading.
const DOT_ORDER: [[u8; 4]; 2] = [[0, 2, 1, 3], [4, 6, 5, 7]];

pub struct Scene {
    pub model: usize,
    pub yaw: f32,
    pub pitch: f32,
    pub auto: bool,
    /// `true`: braille dot rendering (2x4 dots per character), `false`: ASCII ramp.
    pub braille: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            model: 0,
            yaw: 0.6,
            pitch: -0.30,
            auto: true,
            braille: true,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.auto {
            self.yaw += dt * 0.85;
        }
        if self.yaw > PI * 2.0 {
            self.yaw -= PI * 2.0;
        }
    }

    pub fn cycle(&mut self) {
        self.model = (self.model + 1) % MODEL_NAMES.len();
    }

    pub fn toggle_dots(&mut self) {
        self.braille = !self.braille;
    }

    pub fn name(&self) -> &'static str {
        MODEL_NAMES[self.model.min(MODEL_NAMES.len() - 1)]
    }

    pub fn style_name(&self) -> &'static str {
        if self.braille { "dots" } else { "ascii" }
    }
}

fn sphere(out: &mut Vec<Sample>, c: V3, r: f32, nlat: usize, nlon: usize) {
    for i in 1..nlat {
        let phi = PI * i as f32 / nlat as f32;
        let (sp, cp) = phi.sin_cos();
        for j in 0..nlon {
            let theta = 2.0 * PI * j as f32 / nlon as f32;
            let (st, ct) = theta.sin_cos();
            let n = V3::new(sp * ct, cp, sp * st);
            out.push(Sample {
                pos: c.add(n.scale(r)),
                normal: n,
            });
        }
    }
    let top = V3::new(0.0, 1.0, 0.0);
    let bottom = V3::new(0.0, -1.0, 0.0);
    out.push(Sample {
        pos: c.add(top.scale(r)),
        normal: top,
    });
    out.push(Sample {
        pos: c.add(bottom.scale(r)),
        normal: bottom,
    });
}

fn tube(out: &mut Vec<Sample>, a: V3, b: V3, r: f32, steps: usize, ring: usize) {
    let axis = b.sub(a).norm();
    let helper = if axis.y.abs() < 0.9 {
        V3::new(0.0, 1.0, 0.0)
    } else {
        V3::new(1.0, 0.0, 0.0)
    };
    let u = axis.cross(helper).norm();
    let v = axis.cross(u);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let c = a.add(b.sub(a).scale(t));
        for j in 0..ring {
            let ang = 2.0 * PI * j as f32 / ring as f32;
            let (s, k) = ang.sin_cos();
            let n = u.scale(k).add(v.scale(s));
            out.push(Sample {
                pos: c.add(n.scale(r)),
                normal: n,
            });
        }
    }
}

fn capsule(out: &mut Vec<Sample>) {
    let r = 0.52f32;
    let half = 0.50f32;
    let nlon = 128;
    for i in 0..=110 {
        let y = -half + 2.0 * half * i as f32 / 110.0;
        for j in 0..nlon {
            let theta = 2.0 * PI * j as f32 / nlon as f32;
            let (st, ct) = theta.sin_cos();
            let n = V3::new(ct, 0.0, st);
            out.push(Sample {
                pos: V3::new(r * ct, y, r * st),
                normal: n,
            });
        }
    }
    for cap in [-1.0f32, 1.0f32] {
        for i in 1..=28 {
            let phi = (PI / 2.0) * i as f32 / 28.0;
            let (sp, cp) = phi.sin_cos();
            for j in 0..nlon {
                let theta = 2.0 * PI * j as f32 / nlon as f32;
                let (st, ct) = theta.sin_cos();
                let n = V3::new(sp * ct, cap * cp, sp * st);
                out.push(Sample {
                    pos: V3::new(r * sp * ct, cap * (half + r * cp), r * sp * st),
                    normal: n,
                });
            }
        }
    }
}

fn benzene(out: &mut Vec<Sample>) {
    let mut carbons = Vec::with_capacity(6);
    for k in 0..6 {
        let a = PI / 3.0 * k as f32 + PI / 6.0;
        carbons.push(V3::new(a.cos() * 0.78, a.sin() * 0.78, 0.0));
    }
    for k in 0..6 {
        let c = carbons[k];
        sphere(out, c, 0.27, 20, 28);
        tube(out, c, carbons[(k + 1) % 6], 0.045, 28, 10);
        let h = c.scale(1.90);
        sphere(out, h, 0.15, 14, 20);
        tube(out, c, h, 0.035, 20, 8);
    }
}

fn helix(out: &mut Vec<Sample>) {
    let n = 260;
    let turns = 1.9f32;
    let radius = 0.46;
    let height = 2.15;
    let mut s1 = Vec::with_capacity(n + 1);
    let mut s2 = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let ang = t * turns * 2.0 * PI;
        let y = -height / 2.0 + height * t;
        s1.push(V3::new(ang.cos() * radius, y, ang.sin() * radius));
        s2.push(V3::new(
            (ang + PI).cos() * radius,
            y,
            (ang + PI).sin() * radius,
        ));
    }
    for i in 0..n {
        tube(out, s1[i], s1[i + 1], 0.075, 1, 12);
        tube(out, s2[i], s2[i + 1], 0.075, 1, 12);
    }
    for i in (10..=n).step_by(30) {
        tube(out, s1[i], s2[i], 0.035, 20, 8);
    }
}

fn atom(out: &mut Vec<Sample>) {
    sphere(out, V3::new(0.0, 0.0, 0.0), 0.34, 26, 36);
    let orbits = [(0.0f32, 0.0f32), (1.05, 0.55), (-1.05, -0.45)];
    for (tilt, spin) in orbits {
        let e1 = V3::new(spin.cos(), 0.0, spin.sin()).norm();
        let base = V3::new(-spin.sin(), 0.0, spin.cos());
        let (st, ct) = tilt.sin_cos();
        let e2 = V3::new(0.0, 1.0, 0.0).scale(ct).add(base.scale(st)).norm();
        let n = e1.cross(e2).norm();
        let rad = 1.12f32;
        for i in 0..260 {
            let t = 2.0 * PI * i as f32 / 260.0;
            let (sn, cs) = t.sin_cos();
            let c = e1.scale(rad * cs).add(e2.scale(rad * sn));
            let radial = e1.scale(cs).add(e2.scale(sn)).norm();
            for j in 0..10 {
                let p = 2.0 * PI * j as f32 / 10.0;
                let (sp, cp) = p.sin_cos();
                let nn = radial.scale(cp).add(n.scale(sp));
                out.push(Sample {
                    pos: c.add(nn.scale(0.05)),
                    normal: nn,
                });
            }
        }
    }
}

pub fn build(model: usize) -> Vec<Sample> {
    let mut out = Vec::with_capacity(16384);
    match model {
        0 => capsule(&mut out),
        1 => benzene(&mut out),
        2 => helix(&mut out),
        _ => atom(&mut out),
    }
    out
}

fn shade(tint: (u8, u8, u8), b: f32, spec: f32) -> Color {
    let b = b.clamp(0.0, 1.0);
    let k = 0.26 + 0.74 * b;
    let boost = (spec * 130.0).min(120.0) + if b > 0.9 { 45.0 } else { 0.0 };
    let ch = |v: u8| -> u8 { (v as f32 * k + boost).min(255.0) as u8 };
    Color::Rgb(ch(tint.0), ch(tint.1), ch(tint.2))
}

struct Grid {
    w: usize,
    h: usize,
    z: Vec<f32>,
    b: Vec<f32>,
    spec: Vec<f32>,
}

impl Grid {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            z: vec![f32::INFINITY; w * h],
            b: vec![0.0; w * h],
            spec: vec![0.0; w * h],
        }
    }

    fn rasterise(&mut self, scene: &Scene, dot_x: usize, dot_y: usize) {
        let samples = build(scene.model);
        let (sy, cy) = scene.yaw.sin_cos();
        let (sp, cp) = scene.pitch.sin_cos();

        let focal = 2.35f32;
        let dist = 3.3f32;
        let cx = self.w as f32 / 2.0;
        let cyy = self.h as f32 / 2.0;

        let mut projected: Vec<(f32, f32, f32)> = Vec::with_capacity(samples.len());
        let mut max_x = 0.05f32;
        let mut max_y = 0.05f32;
        for s in &samples {
            let p = s.pos.rotate_y(sy, cy).rotate_x(sp, cp);
            let depth = p.z + dist;
            if depth <= 0.15 {
                continue;
            }
            let ix = p.x * focal / depth;
            let iy = p.y * focal / depth;
            max_x = max_x.max(ix.abs());
            max_y = max_y.max(iy.abs());
            projected.push((ix, iy, depth));
        }

        let half_w = (self.w as f32 - 2.0) / 2.0;
        let half_h = (self.h as f32 - 2.0) / 2.0;
        let aspect = dot_x as f32 / dot_y as f32;
        let k = (half_h / (max_y * 1.04))
            .min(half_w / (aspect * max_x * 1.04))
            .max(0.1);

        for &(ix, iy, depth) in &projected {
            let px = cx + ix * k * aspect;
            let py = cyy - iy * k;
            if px < 0.0 || py < 0.0 || px >= self.w as f32 || py >= self.h as f32 {
                continue;
            }
            let idx = py as usize * self.w + px as usize;
            if depth < self.z[idx] {
                self.z[idx] = depth;
            }
        }

        let mut zsmooth = self.z.clone();
        for _ in 0..3 {
            let src = zsmooth.clone();
            for yi in 0..self.h {
                for xi in 0..self.w {
                    if !src[yi * self.w + xi].is_finite() {
                        continue;
                    }
                    let mut sum = 0.0f32;
                    let mut cnt = 0.0f32;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let nx = xi as i32 + dx;
                            let ny = yi as i32 + dy;
                            if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                                continue;
                            }
                            let z = src[ny as usize * self.w + nx as usize];
                            if z.is_finite() {
                                let weight = if dx == 0 && dy == 0 { 2.0 } else { 1.0 };
                                sum += z * weight;
                                cnt += weight;
                            }
                        }
                    }
                    zsmooth[yi * self.w + xi] = sum / cnt;
                }
            }
        }

        let light = V3::new(0.42, 0.55, -0.72).norm();
        let view = V3::new(0.0, 0.0, -1.0);
        let half = light.add(view).norm();

        for yi in 0..self.h {
            for xi in 0..self.w {
                let idx = yi * self.w + xi;
                let z = self.z[idx];
                if !z.is_finite() {
                    continue;
                }
                let at = |x: usize, y: usize| -> f32 {
                    let v = zsmooth[y * self.w + x];
                    if v.is_finite() { v } else { z }
                };
                let zl = if xi > 1 { at(xi - 2, yi) } else { z };
                let zr = if xi + 2 < self.w { at(xi + 2, yi) } else { z };
                let zu = if yi > 1 { at(xi, yi - 2) } else { z };
                let zd = if yi + 2 < self.h { at(xi, yi + 2) } else { z };
                let wx = (z / (focal * k * aspect)).max(0.02);
                let wy = (z / (focal * k)).max(0.02);
                let dzdx = ((zr - zl) / (4.0 * wx)).clamp(-2.5, 2.5);
                let dzdy = ((zd - zu) / (4.0 * wy)).clamp(-2.5, 2.5);
                let n = V3::new(dzdx, -dzdy, -1.0).norm();
                let nd = n.dot(light).max(0.0);
                let mut b = 0.13 + 0.87 * nd;
                b *= (dist / z).clamp(0.84, 1.08);
                self.b[idx] = b.clamp(0.0, 1.0);
                self.spec[idx] = n.dot(half).max(0.0).powf(26.0);
            }
        }
    }
}

fn clear_area(buf: &mut Buffer, area: Rect) {
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.set_char(' ');
                cell.set_fg(Color::Reset);
            }
        }
    }
}

/// Render the 3D scene in braille dot mode (2x4 dots per character cell) or
/// ASCII ramp mode, depending on `scene.braille`.
pub fn render(buf: &mut Buffer, area: Rect, scene: &Scene, tint: (u8, u8, u8)) {
    let w = area.width as usize;
    let h = area.height as usize;
    if w < 10 || h < 5 {
        return;
    }
    clear_area(buf, area);

    if scene.braille {
        let mut grid = Grid::new(w * 2, h * 4);
        grid.rasterise(scene, 1, 1);
        for cy in 0..h {
            for cx in 0..w {
                let mut bits = 0u32;
                let mut sum_b = 0.0f32;
                let mut lit = 0u32;
                let mut best_spec = 0.0f32;
                for dy in 0..4 {
                    for dx in 0..2 {
                        let gx = cx * 2 + dx;
                        let gy = cy * 4 + dy;
                        let idx = gy * grid.w + gx;
                        if !grid.z[idx].is_finite() {
                            continue;
                        }
                        let b = grid.b[idx];
                        let threshold = (DOT_ORDER[dx][dy] as f32 + 0.5) / 8.0;
                        if b > threshold {
                            bits |= BRAILLE_BITS[dx][dy];
                            sum_b += b;
                            lit += 1;
                            best_spec = best_spec.max(grid.spec[idx]);
                        }
                    }
                }
                if bits == 0 {
                    continue;
                }
                let ch = char::from_u32(0x2800 + bits).unwrap_or(' ');
                if let Some(cell) = buf.cell_mut((area.x + cx as u16, area.y + cy as u16)) {
                    cell.set_char(ch);
                    cell.set_fg(shade(tint, sum_b / lit as f32, best_spec));
                }
            }
        }
    } else {
        let mut grid = Grid::new(w, h);
        grid.rasterise(scene, 2, 1);
        for yi in 0..h {
            for xi in 0..w {
                let idx = yi * w + xi;
                if !grid.z[idx].is_finite() {
                    continue;
                }
                let b = grid.b[idx];
                let ramp_idx =
                    (1.0 + b * (RAMP.len() as f32 - 2.0)).min(RAMP.len() as f32 - 1.0) as usize;
                let ch = RAMP[ramp_idx.max(1)];
                if let Some(cell) = buf.cell_mut((area.x + xi as u16, area.y + yi as u16)) {
                    cell.set_char(ch);
                    cell.set_fg(shade(tint, b, grid.spec[idx]));
                }
            }
        }
    }
}
