//! Pure-Rust Apple Liquid Glass optical renderer (platform-independent, software premultiplied BGRA8).
//!
//! Renders an authentic macOS Tahoe / iOS 26 style Liquid Glass rounded surface over a live padded
//! desktop backdrop snapshot:
//! - Fast O(N) 3-pass separable Gaussian blur driven smoothly by `blur_pct` (`0..=100`).
//! - Curved meniscus lens refraction with subtle crystal chromatic dispersion along the rounded bezel.
//! - Vibrant Rec.709 saturation boost so colors behind the glass glow cleanly instead of muddying.
//! - Independent smooth glass body tint controlled by `opacity` (`0.0` = 100% clear crystal glass,
//!   `1.0` = richly tinted frosted glass).
//! - Soft top-surface studio sheen, inner refractive bevel glow, and opposing dual-arc Apple
//!   specular Fresnel rim highlights with an ultra-fine outer contrast hairline.

use crate::canvas::PremulCanvas;

/// Required padding (in pixels) around the card rectangle in the captured backdrop bitmap so both
/// Gaussian blur and curved meniscus refraction never sample dark out-of-bounds pixels.
pub const LIQUID_GLASS_PAD: u32 = 24;

/// Configuration for a single Apple Liquid Glass rounded surface pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidGlassParams {
    /// Blur strength (`0..=100`). At `0`, caller should skip glass capture entirely.
    pub blur_pct: u8,
    /// Independent tint opacity (`0.0` = crystal-clear untinted glass, `1.0` = rich opaque tint).
    pub opacity: f32,
    /// Whether Eqho's dark obsidian palette (`true`) or crisp daylight palette (`false`) is active.
    pub dark_theme: bool,
    /// Rounded corner radius in pixels (e.g. `16.0` for Text Box / Recovery Card, `14.0` for Popup).
    pub radius: f32,
    /// Refraction lens bend multiplier (`1.0` = standard Apple Liquid Glass bezel bend).
    pub refraction_strength: f32,
}

/// Reusable scratch buffers so real-time 20 fps Liquid Glass updates allocate zero heap memory
/// per frame after warmup.
#[derive(Debug, Default)]
pub struct LiquidGlassScratch {
    blur_a: Vec<u8>,
    blur_b: Vec<u8>,
    rim_a: Vec<u8>,
    rim_b: Vec<u8>,
}

/// Render an Apple Liquid Glass rounded card into `dst` (sized `width × height`, premultiplied BGRA8)
/// from `backdrop_bgra` (top-down BGRA8/BGRX8 of size `(width + 2 * pad) × (height + 2 * pad)`).
pub(crate) fn render_liquid_glass(
    dst: &mut PremulCanvas,
    scratch: &mut LiquidGlassScratch,
    backdrop_bgra: &[u8],
    pad: u32,
    width: u32,
    height: u32,
    params: LiquidGlassParams,
) {
    let w = width.max(1);
    let h = height.max(1);
    dst.reset(w, h);

    let bw = w + pad * 2;
    let bh = h + pad * 2;
    let expected = (bw as usize) * (bh as usize) * 4;
    if backdrop_bgra.len() < expected || params.blur_pct == 0 {
        return;
    }

    let blur_f = (f32::from(params.blur_pct.min(100)) / 100.0).clamp(0.0, 1.0);
    let opacity = params.opacity.clamp(0.0, 1.0);
    let dark = params.dark_theme;

    // 3-pass separable box blur radius: 1 px at 5% -> creamy 15 px at 100% (Gaussian σ ≈ 15.5 px).
    let max_r = (pad as usize).saturating_sub(2).min(16);
    let interior_r = ((blur_f.powf(1.1) * 14.0 + 1.2).round() as usize).clamp(1, max_r.max(1));
    // Lightly smoothed rim buffer preserves real lines/colors behind the curved bevel so optical
    // meniscus refraction visibly bends & magnifies details like real thick crystal glass.
    let rim_r = (interior_r / 5).clamp(1, 3).min(max_r.max(1));

    scratch.blur_a.resize(expected, 0);
    scratch.blur_b.resize(expected, 0);
    scratch.rim_a.resize(expected, 0);
    scratch.rim_b.resize(expected, 0);

    box_blur_3pass(
        backdrop_bgra,
        &mut scratch.blur_a,
        &mut scratch.blur_b,
        bw as usize,
        bh as usize,
        interior_r,
    );
    box_blur_2pass(
        backdrop_bgra,
        &mut scratch.rim_a,
        &mut scratch.rim_b,
        bw as usize,
        bh as usize,
        rim_r,
    );

    let blurred = &scratch.blur_a;
    let rim_buf = &scratch.rim_a;

    let hw = (w as f32) * 0.5;
    let hh = (h as f32) * 0.5;
    let r = params.radius.min(hw).min(hh).max(0.0);
    let rim_band = 15.0_f32.min(hw * 0.45).min(hh * 0.45).max(4.0);
    let refract_scale = params.refraction_strength.clamp(0.0, 2.0);

    // Apple vibrancy saturation lift (1.18x -> 1.50x) keeps underlying colors lush & luminous.
    let sat = 1.18 + 0.32 * blur_f;
    // Independent glass body tint: 0.0 opacity => 100% clear crystal glass; 0.30 (Glass preset)
    // => delicate airy ~20% tint; 1.0 => rich frosted card.
    let (tint_r, tint_g, tint_b, tint_a) = if dark {
        (16.0_f32, 18.0_f32, 26.0_f32, opacity * 0.72)
    } else {
        (248.0_f32, 250.0_f32, 255.0_f32, opacity * 0.76)
    };
    let sheen_strength = (if dark { 0.13_f32 } else { 0.28_f32 }) * (1.0 - opacity * 0.42);
    let inner_glow_strength = (if dark { 0.09_f32 } else { 0.15_f32 }) * (0.55 + 0.45 * blur_f);
    let pad_f = pad as f32;
    let bw_i = bw as i32;
    let bh_i = bh as i32;
    let inv_h = 1.0 / (h as f32);

    // Top-left directional light vector for signature Apple Liquid Glass opposing specular arcs.
    let lx = -0.52_f32;
    let ly = -0.854_f32;

    for py in 0..h {
        let fy = (py as f32) + 0.5 - hh;
        let sy_base = (py as f32) + pad_f;
        let v_norm = ((py as f32) + 0.5) * inv_h;
        let top_sheen = (1.0 - v_norm).max(0.0).powf(2.5) * sheen_strength;
        let row_out = (py as usize) * (w as usize) * 4;

        for px in 0..w {
            let fx = (px as f32) + 0.5 - hw;
            let (dist, nx, ny) = sdf_and_normal_rounded_box(fx, fy, hw, hh, r);
            let outer_cov = (0.5 - dist).clamp(0.0, 1.0);
            if outer_cov <= 0.001 {
                continue;
            }

            let sx_base = (px as f32) + pad_f;
            let edge_depth = (-dist).max(0.0);

            // Smooth convex meniscus curve (0.0 in flat reading center -> 1.0 at curved bevel rim).
            let t_edge = (1.0 - (edge_depth / rim_band).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let meniscus = t_edge * t_edge * (3.0 - 2.0 * t_edge);

            // Optical refraction bend along inward normal + delicate chromatic dispersion at lip.
            let bend = meniscus * (4.8 + 8.8 * blur_f) * refract_scale;
            let disp = meniscus * (1.1 + 1.5 * blur_f) * refract_scale;

            let (ib, ig, ir) = sample_bilinear_bgr(
                blurred,
                bw_i,
                bh_i,
                sx_base - nx * (bend * 0.35),
                sy_base - ny * (bend * 0.35),
            );

            let (mut b, mut g, mut cr) = if meniscus > 0.002 {
                let (_, _, rr) = sample_bilinear_bgr(
                    rim_buf,
                    bw_i,
                    bh_i,
                    sx_base - nx * (bend + disp),
                    sy_base - ny * (bend + disp),
                );
                let (_, rg, _) = sample_bilinear_bgr(
                    rim_buf,
                    bw_i,
                    bh_i,
                    sx_base - nx * bend,
                    sy_base - ny * bend,
                );
                let (rb, _, _) = sample_bilinear_bgr(
                    rim_buf,
                    bw_i,
                    bh_i,
                    sx_base - nx * (bend - disp),
                    sy_base - ny * (bend - disp),
                );
                let mix = (meniscus * 0.76).clamp(0.0, 0.76);
                let inv_mix = 1.0 - mix;
                (
                    ib * inv_mix + rb * mix,
                    ig * inv_mix + rg * mix,
                    ir * inv_mix + rr * mix,
                )
            } else {
                (ib, ig, ir)
            };

            // Apple vibrancy saturation lift + subtle optical glass luminance curve.
            let luma = 0.2126 * cr + 0.7152 * g + 0.0722 * b;
            cr = (luma + (cr - luma) * sat).clamp(0.0, 255.0);
            g = (luma + (g - luma) * sat).clamp(0.0, 255.0);
            b = (luma + (b - luma) * sat).clamp(0.0, 255.0);
            if dark {
                cr *= 0.94;
                g *= 0.95;
                b = (b * 0.98 + 2.0).min(255.0);
            } else {
                cr = (cr * 0.97 + 7.0).min(255.0);
                g = (g * 0.98 + 8.0).min(255.0);
                b = (b * 0.99 + 10.0).min(255.0);
            }

            // Smooth independent glass body tint (0%..100% see-through).
            if tint_a > 0.001 {
                let inv_t = 1.0 - tint_a;
                cr = cr * inv_t + tint_r * tint_a;
                g = g * inv_t + tint_g * tint_a;
                b = b * inv_t + tint_b * tint_a;
            }

            // Soft studio top sheen + delicate inner refractive bevel halo.
            let inner_t = (1.0 - (edge_depth / 6.0).clamp(0.0, 1.0)).powi(2);
            let surface_lift = (top_sheen + inner_t * inner_glow_strength).clamp(0.0, 0.45);
            if surface_lift > 0.001 {
                let inv_s = 1.0 - surface_lift;
                cr = cr * inv_s + 255.0 * surface_lift;
                g = g * inv_s + 255.0 * surface_lift;
                b = b * inv_s + 255.0 * surface_lift;
            }

            // Dual opposing Apple Liquid Glass specular Fresnel rim highlights (1.6px perimeter).
            if edge_depth < 2.2 {
                let rim_band_cov = (1.0 - ((edge_depth - 0.55).max(0.0) / 1.35)).clamp(0.0, 1.0);
                let dot_l = nx * lx + ny * ly;
                let spec_top = dot_l.max(0.0).powf(1.3);
                let spec_bot = (-dot_l).max(0.0).powf(1.75) * 0.62;
                let base_rim = if dark { 0.18 } else { 0.24 };
                let rim_alpha =
                    (rim_band_cov * (base_rim + 0.62 * spec_top + 0.42 * spec_bot)).clamp(0.0, 0.92);
                if rim_alpha > 0.001 {
                    let inv_r = 1.0 - rim_alpha;
                    cr = cr * inv_r + 255.0 * rim_alpha;
                    g = g * inv_r + 255.0 * rim_alpha;
                    b = b * inv_r + 255.0 * rim_alpha;
                }
            }

            // Razor-thin outer dark contrast hairline so glass silhouette pops on pure white pages.
            let inner_edge = (-0.25 - dist).clamp(0.0, 1.0);
            let outer_hair = (outer_cov - inner_edge).clamp(0.0, 1.0);
            if outer_hair > 0.001 {
                let dark_k = outer_hair * if dark { 0.26 } else { 0.16 };
                let keep = 1.0 - dark_k;
                cr *= keep;
                g *= keep;
                b *= keep;
            }

            let out_idx = row_out + (px as usize) * 4;
            dst.pixels[out_idx] = (b * outer_cov).round().clamp(0.0, 255.0) as u8;
            dst.pixels[out_idx + 1] = (g * outer_cov).round().clamp(0.0, 255.0) as u8;
            dst.pixels[out_idx + 2] = (cr * outer_cov).round().clamp(0.0, 255.0) as u8;
            dst.pixels[out_idx + 3] = (255.0 * outer_cov).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Analytical signed distance and smooth outward unit normal for a rounded rectangle centered at `(0, 0)`.
#[inline]
fn sdf_and_normal_rounded_box(px: f32, py: f32, hw: f32, hh: f32, r: f32) -> (f32, f32, f32) {
    let bx = (hw - r).max(0.0);
    let by = (hh - r).max(0.0);
    let ax = px.abs();
    let ay = py.abs();
    let qx = ax - bx;
    let qy = ay - by;
    let sx = if px >= 0.0 { 1.0 } else { -1.0 };
    let sy = if py >= 0.0 { 1.0 } else { -1.0 };

    if qx > 0.0 && qy > 0.0 {
        let len = (qx * qx + qy * qy).sqrt().max(1e-5);
        (len - r, (qx / len) * sx, (qy / len) * sy)
    } else {
        let dist = qx.max(qy) - r;
        let diff = qx - qy;
        let t = (diff * 0.25 + 0.5).clamp(0.0, 1.0);
        let nx_raw = t * sx;
        let ny_raw = (1.0 - t) * sy;
        let nlen = (nx_raw * nx_raw + ny_raw * ny_raw).sqrt().max(1e-5);
        (dist, nx_raw / nlen, ny_raw / nlen)
    }
}

/// Bilinear sample `(b, g, r)` from a BGRA8 buffer with clamped edge coordinates.
#[inline]
fn sample_bilinear_bgr(buf: &[u8], w: i32, h: i32, x: f32, y: f32) -> (f32, f32, f32) {
    let cx = x.clamp(0.0, (w - 1).max(0) as f32);
    let cy = y.clamp(0.0, (h - 1).max(0) as f32);
    let x0 = cx.floor() as i32;
    let y0 = cy.floor() as i32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let tx = cx - (x0 as f32);
    let ty = cy - (y0 as f32);
    let wx0 = 1.0 - tx;
    let wy0 = 1.0 - ty;

    let stride = (w as usize) * 4;
    let i00 = (y0 as usize) * stride + (x0 as usize) * 4;
    let i10 = (y0 as usize) * stride + (x1 as usize) * 4;
    let i01 = (y1 as usize) * stride + (x0 as usize) * 4;
    let i11 = (y1 as usize) * stride + (x1 as usize) * 4;

    let w00 = wx0 * wy0;
    let w10 = tx * wy0;
    let w01 = wx0 * ty;
    let w11 = tx * ty;

    let b = f32::from(buf[i00]) * w00
        + f32::from(buf[i10]) * w10
        + f32::from(buf[i01]) * w01
        + f32::from(buf[i11]) * w11;
    let g = f32::from(buf[i00 + 1]) * w00
        + f32::from(buf[i10 + 1]) * w10
        + f32::from(buf[i01 + 1]) * w01
        + f32::from(buf[i11 + 1]) * w11;
    let r = f32::from(buf[i00 + 2]) * w00
        + f32::from(buf[i10 + 2]) * w10
        + f32::from(buf[i01 + 2]) * w01
        + f32::from(buf[i11 + 2]) * w11;
    (b, g, r)
}

/// Fast O(W*H) 3-pass separable sliding-window box blur (Gaussian approximation); output in `a`.
fn box_blur_3pass(src: &[u8], a: &mut [u8], b: &mut [u8], w: usize, h: usize, radius: usize) {
    box_blur_h(src, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
    box_blur_h(a, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
    box_blur_h(a, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
}

/// Fast O(W*H) 2-pass separable sliding-window box blur for crisp optical rim refraction; output in `a`.
fn box_blur_2pass(src: &[u8], a: &mut [u8], b: &mut [u8], w: usize, h: usize, radius: usize) {
    box_blur_h(src, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
    box_blur_h(a, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
}

fn box_blur_h(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let r = radius.max(1);
    let win = (2 * r + 1) as u32;
    let half = win / 2;
    let max_x = w - 1;

    for y in 0..h {
        let row = y * w * 4;
        let mut sb: u32 = u32::from(src[row]) * ((r + 1) as u32);
        let mut sg: u32 = u32::from(src[row + 1]) * ((r + 1) as u32);
        let mut sr: u32 = u32::from(src[row + 2]) * ((r + 1) as u32);

        for k in 1..=r {
            let sx = k.min(max_x);
            let idx = row + sx * 4;
            sb += u32::from(src[idx]);
            sg += u32::from(src[idx + 1]);
            sr += u32::from(src[idx + 2]);
        }

        for x in 0..w {
            let out = row + x * 4;
            dst[out] = ((sb + half) / win).min(255) as u8;
            dst[out + 1] = ((sg + half) / win).min(255) as u8;
            dst[out + 2] = ((sr + half) / win).min(255) as u8;
            dst[out + 3] = 255;

            let rem_x = x.saturating_sub(r);
            let add_x = (x + r + 1).min(max_x);
            let r_idx = row + rem_x * 4;
            let a_idx = row + add_x * 4;
            sb = sb + u32::from(src[a_idx]) - u32::from(src[r_idx]);
            sg = sg + u32::from(src[a_idx + 1]) - u32::from(src[r_idx + 1]);
            sr = sr + u32::from(src[a_idx + 2]) - u32::from(src[r_idx + 2]);
        }
    }
}

fn box_blur_v(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let r = radius.max(1);
    let win = (2 * r + 1) as u32;
    let half = win / 2;
    let stride = w * 4;
    let max_y = h - 1;

    for x in 0..w {
        let col = x * 4;
        let mut sb: u32 = u32::from(src[col]) * ((r + 1) as u32);
        let mut sg: u32 = u32::from(src[col + 1]) * ((r + 1) as u32);
        let mut sr: u32 = u32::from(src[col + 2]) * ((r + 1) as u32);

        for k in 1..=r {
            let sy = k.min(max_y);
            let idx = sy * stride + col;
            sb += u32::from(src[idx]);
            sg += u32::from(src[idx + 1]);
            sr += u32::from(src[idx + 2]);
        }

        for y in 0..h {
            let out = y * stride + col;
            dst[out] = ((sb + half) / win).min(255) as u8;
            dst[out + 1] = ((sg + half) / win).min(255) as u8;
            dst[out + 2] = ((sr + half) / win).min(255) as u8;
            dst[out + 3] = 255;

            let rem_y = y.saturating_sub(r);
            let add_y = (y + r + 1).min(max_y);
            let r_idx = rem_y * stride + col;
            let a_idx = add_y * stride + col;
            sb = sb + u32::from(src[a_idx]) - u32::from(src[r_idx]);
            sg = sg + u32::from(src[a_idx + 1]) - u32::from(src[r_idx + 1]);
            sr = sr + u32::from(src[a_idx + 2]) - u32::from(src[r_idx + 2]);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn synthetic_backdrop(w: u32, h: u32) -> Vec<u8> {
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        for y in 0..h {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                let stripe = ((x / 18) % 3) as u8;
                let (mut r, mut g, mut b) = match stripe {
                    0 => (42u8, 128u8, 245u8),
                    1 => (240u8, 86u8, 134u8),
                    _ => (28u8, 30u8, 42u8),
                };
                if ((y / 20) % 2) == 0 && (x % 36) < 4 {
                    r = 250;
                    g = 245;
                    b = 225;
                }
                bgra[idx] = b;
                bgra[idx + 1] = g;
                bgra[idx + 2] = r;
                bgra[idx + 3] = 255;
            }
        }
        bgra
    }

    #[test]
    fn liquid_glass_blurs_interior_clips_rounded_corners_and_adds_specular_rim() {
        let w = 240u32;
        let h = 84u32;
        let pad = LIQUID_GLASS_PAD;
        let bg = synthetic_backdrop(w + pad * 2, h + pad * 2);
        let mut canvas = PremulCanvas::new(w, h);
        let mut scratch = LiquidGlassScratch::default();

        render_liquid_glass(
            &mut canvas,
            &mut scratch,
            &bg,
            pad,
            w,
            h,
            LiquidGlassParams {
                blur_pct: 80,
                opacity: 0.30,
                dark_theme: true,
                radius: 16.0,
                refraction_strength: 1.0,
            },
        );

        assert_eq!(canvas.pixels[3], 0);
        let center = ((h / 2) * w + (w / 2)) as usize * 4;
        assert_eq!(canvas.pixels[center + 3], 255);

        let top_rim = (w + (w / 3)) as usize * 4;
        let mid_body = ((h / 2) * w + (w / 3)) as usize * 4;
        let top_luma = u16::from(canvas.pixels[top_rim])
            + u16::from(canvas.pixels[top_rim + 1])
            + u16::from(canvas.pixels[top_rim + 2]);
        let mid_luma = u16::from(canvas.pixels[mid_body])
            + u16::from(canvas.pixels[mid_body + 1])
            + u16::from(canvas.pixels[mid_body + 2]);
        assert!(
            top_luma > mid_luma,
            "top specular rim ({top_luma}) should brighten above interior ({mid_luma})"
        );
    }

    #[test]
    fn liquid_glass_zero_opacity_stays_crystal_clear_and_distinct_from_high_opacity() {
        let w = 160u32;
        let h = 64u32;
        let pad = LIQUID_GLASS_PAD;
        let bg = synthetic_backdrop(w + pad * 2, h + pad * 2);
        let mut clear_canvas = PremulCanvas::new(w, h);
        let mut tinted_canvas = PremulCanvas::new(w, h);
        let mut scratch = LiquidGlassScratch::default();

        render_liquid_glass(
            &mut clear_canvas,
            &mut scratch,
            &bg,
            pad,
            w,
            h,
            LiquidGlassParams {
                blur_pct: 75,
                opacity: 0.0,
                dark_theme: true,
                radius: 16.0,
                refraction_strength: 1.0,
            },
        );
        render_liquid_glass(
            &mut tinted_canvas,
            &mut scratch,
            &bg,
            pad,
            w,
            h,
            LiquidGlassParams {
                blur_pct: 75,
                opacity: 0.90,
                dark_theme: true,
                radius: 16.0,
                refraction_strength: 1.0,
            },
        );

        let mid = ((h / 2) * w + (w / 2)) as usize * 4;
        let clear_sum = u16::from(clear_canvas.pixels[mid])
            + u16::from(clear_canvas.pixels[mid + 1])
            + u16::from(clear_canvas.pixels[mid + 2]);
        let tinted_sum = u16::from(tinted_canvas.pixels[mid])
            + u16::from(tinted_canvas.pixels[mid + 1])
            + u16::from(tinted_canvas.pixels[mid + 2]);
        assert!(
            clear_sum > tinted_sum + 30,
            "100% see-through crystal glass ({clear_sum}) should let significantly more backdrop light through than dark-tinted glass ({tinted_sum})"
        );
    }

    #[test]
    fn liquid_glass_optional_visual_showcase_bmp() {
        let Some(dir) = std::env::var_os("EQHO_DUMP_SCREENSHOTS").map(std::path::PathBuf::from) else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();

        let total_w = 880u32;
        let total_h = 340u32;
        let mut scene = vec![0u8; (total_w as usize) * (total_h as usize) * 4];
        for y in 0..total_h {
            let v = (y as f32) / (total_h as f32);
            let is_light_half = y >= total_h / 2;
            for x in 0..total_w {
                let u = (x as f32) / (total_w as f32);
                let (mut r, mut g, mut b) = if is_light_half {
                    (
                        236.0 - 25.0 * u + 16.0 * (u * std::f32::consts::TAU).sin(),
                        240.0 - 15.0 * v + 12.0 * (v * std::f32::consts::TAU).cos(),
                        248.0 - 12.0 * u,
                    )
                } else {
                    (
                        18.0 + 35.0 * u + 22.0 * (u * 9.0).sin().max(0.0),
                        22.0 + 48.0 * (1.0 - u) + 30.0 * (v * 8.0).cos().max(0.0),
                        38.0 + 82.0 * u,
                    )
                };
                let orbs: [(f32, f32, f32, [f32; 3]); 6] = [
                    (150.0, 90.0, 62.0, [56.0, 148.0, 255.0]),
                    (310.0, 110.0, 56.0, [250.0, 92.0, 145.0]),
                    (590.0, 90.0, 64.0, [132.0, 94.0, 255.0]),
                    (740.0, 105.0, 54.0, [48.0, 212.0, 168.0]),
                    (220.0, 255.0, 66.0, [255.0, 142.0, 66.0]),
                    (660.0, 255.0, 64.0, [52.0, 138.0, 255.0]),
                ];
                for &(ox, oy, orad, col) in &orbs {
                    let dx = (x as f32) - ox;
                    let dy = (y as f32) - oy;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < orad {
                        let k = (1.0 - d / orad).powf(1.3) * 0.85;
                        r = r * (1.0 - k) + col[0] * k;
                        g = g * (1.0 - k) + col[1] * k;
                        b = b * (1.0 - k) + col[2] * k;
                    }
                }
                if (x % 44) < 3 || (y % 34) < 2 {
                    let k = 0.28_f32;
                    let line_c = if is_light_half { 36.0 } else { 235.0 };
                    r = r * (1.0 - k) + line_c * k;
                    g = g * (1.0 - k) + line_c * k;
                    b = b * (1.0 - k) + line_c * k;
                }
                let idx = ((y * total_w + x) * 4) as usize;
                scene[idx] = b.clamp(0.0, 255.0) as u8;
                scene[idx + 1] = g.clamp(0.0, 255.0) as u8;
                scene[idx + 2] = r.clamp(0.0, 255.0) as u8;
                scene[idx + 3] = 255;
            }
        }

        let pad = LIQUID_GLASS_PAD;
        let card_w = 370u32;
        let card_h = 104u32;
        let cards: [(u32, u32, LiquidGlassParams); 4] = [
            (
                44,
                34,
                LiquidGlassParams {
                    blur_pct: 80,
                    opacity: 0.30,
                    dark_theme: true,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            ),
            (
                466,
                34,
                LiquidGlassParams {
                    blur_pct: 80,
                    opacity: 0.0,
                    dark_theme: true,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            ),
            (
                44,
                204,
                LiquidGlassParams {
                    blur_pct: 80,
                    opacity: 0.30,
                    dark_theme: false,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            ),
            (
                466,
                204,
                LiquidGlassParams {
                    blur_pct: 80,
                    opacity: 0.0,
                    dark_theme: false,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            ),
        ];

        let mut scratch = LiquidGlassScratch::default();
        let mut card_canvas = PremulCanvas::new(card_w, card_h);
        let mut composite = scene.clone();

        for (cx, cy, params) in cards {
            let bw = card_w + pad * 2;
            let bh = card_h + pad * 2;
            let mut crop = vec![0u8; (bw as usize) * (bh as usize) * 4];
            for y in 0..bh {
                let sy = ((cy as i32) - (pad as i32) + (y as i32)).clamp(0, (total_h - 1) as i32) as u32;
                for x in 0..bw {
                    let sx = ((cx as i32) - (pad as i32) + (x as i32)).clamp(0, (total_w - 1) as i32) as u32;
                    let src_i = ((sy * total_w + sx) * 4) as usize;
                    let dst_i = ((y * bw + x) * 4) as usize;
                    crop[dst_i..dst_i + 4].copy_from_slice(&scene[src_i..src_i + 4]);
                }
            }
            render_liquid_glass(&mut card_canvas, &mut scratch, &crop, pad, card_w, card_h, params);
            for y in 0..card_h {
                for x in 0..card_w {
                    let si = ((y * card_w + x) * 4) as usize;
                    let a = f32::from(card_canvas.pixels[si + 3]) / 255.0;
                    if a <= 0.001 {
                        continue;
                    }
                    let inv = 1.0 - a;
                    let di = (((cy + y) * total_w + (cx + x)) * 4) as usize;
                    for c in 0..3 {
                        let v = f32::from(card_canvas.pixels[si + c]) + f32::from(composite[di + c]) * inv;
                        composite[di + c] = v.round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }

        let pixel_bytes = composite.len() as u32;
        let file_size = 54 + pixel_bytes;
        let mut bmp = Vec::with_capacity(file_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&(total_w as i32).to_le_bytes());
        bmp.extend_from_slice(&(-(total_h as i32)).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&32u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&pixel_bytes.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&composite);
        std::fs::write(dir.join("17_liquid_glass_showcase.bmp"), bmp).unwrap();
    }
}
