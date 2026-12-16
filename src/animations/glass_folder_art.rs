//! Procedural domain-warped liquid & streak canvas art generator in pure Rust,
//! matching the original JavaScript Glass Folder palette presets.

#[derive(Clone, Copy)]
enum ArtStyle {
    Marble,
    Streak,
}

#[derive(Clone)]
struct ArtPreset {
    style: ArtStyle,
    colors: &'static [&'static str],
    scale: f64,
    warp: f64,
    angle: f64,
    gloss: f64,
    veins: f64,
}

fn preset_for(key: &str) -> ArtPreset {
    match key {
        "ember" => ArtPreset {
            style: ArtStyle::Marble,
            colors: &[
                "#07090c", "#16252c", "#3d5f68", "#1a1416", "#a3201a", "#ef4a2b", "#ff8a5c",
            ],
            scale: 0.62,
            warp: 3.2,
            angle: -0.5,
            gloss: 0.55,
            veins: 0.6,
        },
        "dusk" => ArtPreset {
            style: ArtStyle::Marble,
            colors: &[
                "#120c18", "#3e2850", "#8f6c9c", "#2b1a24", "#b3502f", "#eab08a", "#fbe7d2",
            ],
            scale: 0.75,
            warp: 3.6,
            angle: 0.8,
            gloss: 0.5,
            veins: 0.5,
        },
        "glacier" => ArtPreset {
            style: ArtStyle::Streak,
            colors: &[
                "#f7f8fa", "#d9e2ea", "#9fb4c7", "#e8edf2", "#bccbd8", "#ffffff",
            ],
            scale: 0.7,
            warp: 1.6,
            angle: 0.35,
            gloss: 0.25,
            veins: 0.0,
        },
        "verdant" => ArtPreset {
            style: ArtStyle::Marble,
            colors: &[
                "#070b08", "#173024", "#4f7a5a", "#141812", "#a7843a", "#e9cf87", "#fbf3d6",
            ],
            scale: 0.7,
            warp: 3.4,
            angle: 2.1,
            gloss: 0.5,
            veins: 0.5,
        },
        _ => ArtPreset {
            style: ArtStyle::Streak,
            colors: &[
                "#f4efe9", "#e9c2b8", "#c2433f", "#2a1e2a", "#22395e", "#6f97c2", "#e5edf4",
            ],
            scale: 0.7,
            warp: 1.4,
            angle: -0.62,
            gloss: 0.18,
            veins: 0.0,
        },
    }
}

fn hex_to_rgb(hex: &str) -> [f64; 3] {
    let clean = hex.trim().trim_start_matches('#');
    let parsed = u32::from_str_radix(clean, 16).unwrap_or(0x808080);
    [
        ((parsed >> 16) & 255) as f64,
        ((parsed >> 8) & 255) as f64,
        (parsed & 255) as f64,
    ]
}

struct Rng {
    state: u32,
}

impl Rng {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }
    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4_294_967_296.0
    }
}

struct FbmNoise {
    perm: [u8; 512],
    grad: [f64; 512],
}

impl FbmNoise {
    fn new(seed: u32) -> Self {
        let mut r = Rng::new(seed);
        let mut p: Vec<u8> = (0..=255).collect();
        for i in (1..256).rev() {
            let j = (r.next_f64() * ((i + 1) as f64)).floor() as usize;
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for (i, slot) in perm.iter_mut().enumerate() {
            *slot = p[i & 255];
        }
        let mut grad = [0.0f64; 512];
        for i in 0..256 {
            let a = r.next_f64() * std::f64::consts::TAU;
            grad[i * 2] = a.cos();
            grad[i * 2 + 1] = a.sin();
        }
        Self { perm, grad }
    }

    fn noise(&self, x: f64, y: f64) -> f64 {
        let xi = x.floor() as i32;
        let yi = y.floor() as i32;
        let xf = x - (xi as f64);
        let yf = y - (yi as f64);
        let xx = (xi & 255) as usize;
        let yy = (yi & 255) as usize;
        let h00 = (self.perm[xx + (self.perm[yy] as usize)] as usize) * 2;
        let h10 = (self.perm[xx + 1 + (self.perm[yy] as usize)] as usize) * 2;
        let h01 = (self.perm[xx + (self.perm[yy + 1] as usize)] as usize) * 2;
        let h11 = (self.perm[xx + 1 + (self.perm[yy + 1] as usize)] as usize) * 2;
        let d00 = self.grad[h00] * xf + self.grad[h00 + 1] * yf;
        let d10 = self.grad[h10] * (xf - 1.0) + self.grad[h10 + 1] * yf;
        let d01 = self.grad[h01] * xf + self.grad[h01 + 1] * (yf - 1.0);
        let d11 = self.grad[h11] * (xf - 1.0) + self.grad[h11 + 1] * (yf - 1.0);
        let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
        let v = yf * yf * yf * (yf * (yf * 6.0 - 15.0) + 10.0);
        d00 + u * (d10 - d00) + v * (d01 - d00 + u * (d11 - d01 - d10 + d00))
    }

    fn fbm(&self, mut x: f64, mut y: f64, octaves: usize) -> f64 {
        let mut sum = 0.0;
        let mut amp = 0.5;
        for _ in 0..octaves {
            sum += amp * self.noise(x, y);
            let nx = 1.6 * x + 1.2 * y + 7.1;
            y = -1.2 * x + 1.6 * y + 3.3;
            x = nx;
            amp *= 0.5;
        }
        sum
    }
}

/// Generate RGBA pixel buffer for a glass folder artwork surface.
pub fn generate_rgba(width: usize, height: usize, preset_key: &str, seed: u32) -> Vec<u8> {
    let w = width.max(1);
    let h = height.max(1);
    let recipe = preset_for(preset_key);
    let stops: Vec<(f64, [f64; 3])> = recipe
        .colors
        .iter()
        .enumerate()
        .map(|(i, c)| {
            (
                i as f64 / ((recipe.colors.len() - 1).max(1) as f64),
                hex_to_rgb(c),
            )
        })
        .collect();

    let fbm = FbmNoise::new(seed.wrapping_mul(977).wrapping_add(13));
    let mut r = Rng::new(seed.wrapping_add(1));
    let ox = r.next_f64() * 50.0;
    let oy = r.next_f64() * 50.0;
    let angle = recipe.angle + (r.next_f64() - 0.5) * 0.5;
    let ca = angle.cos();
    let sa = angle.sin();
    let m = (w.min(h) as f64).max(1.0);
    let streak = matches!(recipe.style, ArtStyle::Streak);

    let gw = w.div_ceil(2) + 3;
    let gh = h.div_ceil(2) + 3;
    let mut g_field = vec![0.0f64; gw * gh];
    let mut g_q = vec![0.0f64; gw * gh];

    for gy in 0..gh {
        for gx in 0..gw {
            let u = (((gx as f64 - 1.0) * 2.0) - (w as f64) * 0.5) / m;
            let v = (((gy as f64 - 1.0) * 2.0) - (h as f64) * 0.5) / m;
            let mut px = (u * ca - v * sa) * recipe.scale;
            let mut py = (u * sa + v * ca) * recipe.scale;
            if streak {
                px *= 0.14;
                py *= 2.2;
            }
            px += ox;
            py += oy;
            let qx = fbm.fbm(px, py, 3);
            let qy = fbm.fbm(px + 5.2, py + 1.3, 3);
            let rx = fbm.fbm(px + recipe.warp * qx + 1.7, py + recipe.warp * qy + 9.2, 3);
            let ry = fbm.fbm(px + recipe.warp * qx + 8.3, py + recipe.warp * qy + 2.8, 3);
            g_field[gy * gw + gx] = fbm.fbm(px + recipe.warp * rx, py + recipe.warp * ry, 4);
            g_q[gy * gw + gx] = (qx * qx + qy * qy).sqrt();
        }
    }

    let cr = |a: f64, b: f64, c: f64, d: f64| (-a + 9.0 * b + 9.0 * c - d) / 16.0;
    let mut t_buf = vec![0.0f64; w * gh];
    for gy in 0..gh {
        let row_off = gy * gw;
        for x in 0..w {
            let c = (x >> 1) + 1;
            t_buf[gy * w + x] = if (x & 1) == 1 {
                cr(
                    g_field[row_off + c - 1],
                    g_field[row_off + c],
                    g_field[row_off + c + 1],
                    g_field[row_off + c + 2],
                )
            } else {
                g_field[row_off + c]
            };
        }
    }

    let mut field = vec![0.0f64; w * h];
    let mut q_buf = vec![0.0f64; w * h];
    for y in 0..h {
        let c = (y >> 1) + 1;
        for x in 0..w {
            field[y * w + x] = if (y & 1) == 1 {
                cr(
                    t_buf[(c - 1) * w + x],
                    t_buf[c * w + x],
                    t_buf[(c + 1) * w + x],
                    t_buf[(c + 2) * w + x],
                )
            } else {
                t_buf[c * w + x]
            };
            let gx = (x >> 1) + 1;
            let q0 = g_q[c * gw + gx];
            let qx = if (x & 1) == 1 {
                (q0 + g_q[c * gw + gx + 1]) * 0.5
            } else {
                q0
            };
            let q1 = if (y & 1) == 1 {
                if (x & 1) == 1 {
                    (g_q[(c + 1) * gw + gx] + g_q[(c + 1) * gw + gx + 1]) * 0.5
                } else {
                    g_q[(c + 1) * gw + gx]
                }
            } else {
                qx
            };
            q_buf[y * w + x] = (qx + q1) * 0.5;
        }
    }

    let stride = (field.len() / 4096).max(1);
    let mut sample: Vec<f64> = field.iter().step_by(stride).copied().collect();
    sample.sort_by(|a, b| a.total_cmp(b));
    let lo = sample.get((sample.len() * 2) / 100).copied().unwrap_or(0.0);
    let hi = sample
        .get((sample.len() * 98) / 100)
        .copied()
        .unwrap_or(1.0);
    let norm = 1.0 / if (hi - lo).abs() > 1e-6 { hi - lo } else { 1.0 };

    let (lx, ly, lz) = (-0.55, -0.65, 0.52);
    let slope = norm * m * 0.012;
    let mut pixels = vec![0u8; w * h * 4];

    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let t = ((field[i] - lo) * norm).clamp(0.0, 1.0);
            let mut j = 1usize;
            while j < stops.len() - 1 && stops[j].0 < t {
                j += 1;
            }
            let a = &stops[j - 1];
            let b = &stops[j];
            let span = if (b.0 - a.0).abs() > 1e-6 {
                b.0 - a.0
            } else {
                1.0
            };
            let mut f = ((t - a.0) / span).clamp(0.0, 1.0);
            f = f * f * (3.0 - 2.0 * f);

            let gx_val = (field[if x + 1 < w { i + 1 } else { i }]
                - field[if x > 0 { i - 1 } else { i }])
                * slope;
            let gy_val = (field[if y + 1 < h { i + w } else { i }]
                - field[if y > 0 { i - w } else { i }])
                * slope;
            let nd = (-gx_val * lx - gy_val * ly + lz)
                / (gx_val * gx_val + gy_val * gy_val + 1.0).sqrt();
            let spec = nd.max(0.0).powi(24) * recipe.gloss * 255.0;
            let silk = 1.0 + 0.035 * (t * 150.0 + q_buf[i] * 24.0).sin();
            let vein = recipe.veins * (1.0 - (q_buf[i] - 0.42).abs() * 14.0).max(0.0) * 0.6;
            let lit = (0.82 + 0.28 * nd) * silk * (1.0 - vein);

            let out = i * 4;
            pixels[out] = ((a.1[0] + (b.1[0] - a.1[0]) * f) * lit + spec).clamp(0.0, 255.0) as u8;
            pixels[out + 1] =
                ((a.1[1] + (b.1[1] - a.1[1]) * f) * lit + spec).clamp(0.0, 255.0) as u8;
            pixels[out + 2] =
                ((a.1[2] + (b.1[2] - a.1[2]) * f) * lit + spec).clamp(0.0, 255.0) as u8;
            pixels[out + 3] = 255;
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_expected_rgba_buffer_deterministically() {
        let a = generate_rgba(40, 30, "ember", 3);
        let b = generate_rgba(40, 30, "ember", 3);
        assert_eq!(a.len(), 40 * 30 * 4);
        assert_eq!(a, b);
        assert!(a.chunks_exact(4).all(|px| px[3] == 255));
    }

    #[test]
    fn distinct_presets_produce_distinct_art() {
        let ember = generate_rgba(24, 24, "ember", 3);
        let aurora = generate_rgba(24, 24, "aurora", 7);
        assert_ne!(ember, aurora);
    }
}
