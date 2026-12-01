//! Pure-Rust Apple Liquid Glass optical renderer (platform-independent, software premultiplied BGRA8).
//!
//! Renders an authentic macOS Tahoe / iOS 26 style Liquid Glass rounded surface over a live padded
//! desktop backdrop snapshot:
//! - Truly continuous `0%..=100%` blur ramp (fractional sub-pixel mist at `5%` through deep creamy
//!   Gaussian frost at `100%`, with zero sudden binary jump when moving off `0%`).
//! - Proportional curved meniscus lens refraction + subtle crystal chromatic dispersion along the
//!   rounded bezel.
//! - Vibrant Rec.709 saturation boost so colors behind the glass glow cleanly instead of muddying.
//! - Smooth independent glass body tint controlled by `opacity` (`0.0` = 100% clear crystal glass,
//!   `1.0` = richly tinted frosted glass).
//! - Proportionally ramped studio top sheen, inner refractive bevel glow, and opposing dual-arc
//!   Apple specular Fresnel rim highlights with an ultra-fine outer contrast hairline.
//! - Also provides an ultra-fast capsule glass backdrop blur + refraction helper for the floating
//!   dictation pill (both Dark and Light themes).

use crate::canvas::PremulCanvas;

/// Required padding (in pixels) around the card rectangle in the captured backdrop bitmap so both
/// deep `100%` Gaussian blur and curved meniscus refraction never sample out-of-bounds pixels.
pub const LIQUID_GLASS_PAD: u32 = 32;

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
///
/// Every optical component — blur kernel radius, refraction bend, prismatic dispersion, saturation
/// vibrancy, top sheen, and dual-arc specular rim — scales continuously with `params.blur_pct` from
/// `0%` to `100%` so adjusting the blur slider produces a smooth, gradual visual progression.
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

    let blur_pct = params.blur_pct.min(100);
    let blur_f = (f32::from(blur_pct) / 100.0).clamp(0.0, 1.0);
    let opacity = params.opacity.clamp(0.0, 1.0);
    let dark = params.dark_theme;

    // Perceptually uniform blur kernel across every 5% notch from 5% to 100% (zero plateaus):
    //   5%  -> 1-pass r=1 @ 0.30x crossfade (σ ≈ 0.3 px, crisp airy mist)
    //  10%  -> 1-pass r=1 @ 0.65x crossfade (σ ≈ 0.55 px)
    //  15%  -> 1-pass r=1                   (σ ≈ 0.82 px)
    //  20%  -> 2-pass r=1                   (σ ≈ 1.15 px)
    //  25%  -> 3-pass r=1                   (σ ≈ 1.41 px, light frost)
    //  30%  -> 2-pass r=2                   (σ ≈ 2.00 px)
    //  35%  -> 3-pass r=2                   (σ ≈ 2.45 px)
    //  50%  -> 3-pass r=5                   (σ ≈ 5.48 px, classic frosted glass)
    //  75%  -> 3-pass r=12                  (σ ≈ 12.5 px, deep Apple Liquid Glass)
    // 100%  -> 3-pass r=20                  (σ ≈ 20.5 px, ultra-creamy heavy frost)
    let max_r = (pad as usize).saturating_sub(2).clamp(2, 20);

    scratch.blur_a.resize(expected, 0);
    scratch.blur_b.resize(expected, 0);
    scratch.rim_a.resize(expected, 0);
    scratch.rim_b.resize(expected, 0);

    if blur_pct <= 15 {
        box_blur_1pass(
            backdrop_bgra,
            &mut scratch.blur_a,
            &mut scratch.blur_b,
            bw as usize,
            bh as usize,
            1,
        );
        let t = (f32::from(blur_pct) / 15.0).clamp(0.24, 1.0);
        if t < 0.999 {
            lerp_bgra_in_place(backdrop_bgra, &mut scratch.blur_a, t);
        }
        scratch.rim_a.copy_from_slice(backdrop_bgra);
    } else if blur_pct <= 22 {
        box_blur_2pass(
            backdrop_bgra,
            &mut scratch.blur_a,
            &mut scratch.blur_b,
            bw as usize,
            bh as usize,
            1,
        );
        scratch.rim_a.copy_from_slice(backdrop_bgra);
    } else if blur_pct <= 27 {
        box_blur_3pass(
            backdrop_bgra,
            &mut scratch.blur_a,
            &mut scratch.blur_b,
            bw as usize,
            bh as usize,
            1,
        );
        box_blur_1pass(
            backdrop_bgra,
            &mut scratch.rim_a,
            &mut scratch.rim_b,
            bw as usize,
            bh as usize,
            1,
        );
    } else if blur_pct <= 32 {
        box_blur_2pass(
            backdrop_bgra,
            &mut scratch.blur_a,
            &mut scratch.blur_b,
            bw as usize,
            bh as usize,
            2.min(max_r),
        );
        box_blur_1pass(
            backdrop_bgra,
            &mut scratch.rim_a,
            &mut scratch.rim_b,
            bw as usize,
            bh as usize,
            1,
        );
    } else {
        let t = ((blur_f - 0.35) / 0.65).clamp(0.0, 1.0);
        let r = (2.0 + t.powf(1.25) * ((max_r - 2) as f32))
            .round()
            .clamp(2.0, max_r as f32) as usize;
        let rim_r = (r / 6).clamp(1, 3).min(max_r);
        box_blur_3pass(
            backdrop_bgra,
            &mut scratch.blur_a,
            &mut scratch.blur_b,
            bw as usize,
            bh as usize,
            r,
        );
        box_blur_2pass(
            backdrop_bgra,
            &mut scratch.rim_a,
            &mut scratch.rim_b,
            bw as usize,
            bh as usize,
            rim_r,
        );
    }

    let blurred = &scratch.blur_a;
    let rim_buf = &scratch.rim_a;

    let hw = (w as f32) * 0.5;
    let hh = (h as f32) * 0.5;
    let r = params.radius.min(hw).min(hh).max(0.0);
    let rim_band = 15.0_f32.min(hw * 0.45).min(hh * 0.45).max(4.0);
    let refract_scale = params.refraction_strength.clamp(0.0, 2.0);

    // Every optical effect ramps smoothly from 0 at blur=0% to full Apple Liquid Glass at 100%,
    // eliminating the abrupt 0% -> 5% visual cliff.
    let rim_ramp = blur_f.powf(0.75);
    let sat = 1.0 + 0.48 * blur_f;

    // Tint alpha transitions continuously from flat-panel opacity (0.91 dark / 0.95 light at 0%
    // blur) down to airy translucent glass (0.68 dark / 0.72 light at 100% blur).
    let (tint_r, tint_g, tint_b, tint_a) = if dark {
        let max_a = 0.91 - 0.23 * blur_f;
        (18.0_f32, 20.0_f32, 27.0_f32, opacity * max_a)
    } else {
        let max_a = 0.95 - 0.23 * blur_f;
        (248.0_f32, 250.0_f32, 255.0_f32, opacity * max_a)
    };
    let sheen_strength =
        (if dark { 0.13_f32 } else { 0.28_f32 }) * (1.0 - opacity * 0.42) * rim_ramp;
    let inner_glow_strength = (if dark { 0.09_f32 } else { 0.15_f32 }) * blur_f;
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

            // Proportional optical refraction bend + subtle crystal chromatic dispersion at lip.
            let bend = meniscus * (12.8 * blur_f) * refract_scale;
            let disp = meniscus * (2.4 * blur_f) * refract_scale;

            let (ib, ig, ir) = sample_bilinear_bgr(
                blurred,
                bw_i,
                bh_i,
                sx_base - nx * (bend * 0.35),
                sy_base - ny * (bend * 0.35),
            );

            let (mut b, mut g, mut cr) = if meniscus > 0.002 && blur_f > 0.04 {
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
                let mix = (meniscus * 0.76 * rim_ramp).clamp(0.0, 0.76);
                let inv_mix = 1.0 - mix;
                (
                    ib * inv_mix + rb * mix,
                    ig * inv_mix + rg * mix,
                    ir * inv_mix + rr * mix,
                )
            } else {
                (ib, ig, ir)
            };

            // Proportional Apple vibrancy saturation lift + optical glass luminance curve.
            let luma = 0.2126 * cr + 0.7152 * g + 0.0722 * b;
            cr = (luma + (cr - luma) * sat).clamp(0.0, 255.0);
            g = (luma + (g - luma) * sat).clamp(0.0, 255.0);
            b = (luma + (b - luma) * sat).clamp(0.0, 255.0);
            if dark {
                cr *= 1.0 - 0.06 * blur_f;
                g *= 1.0 - 0.05 * blur_f;
                b = (b * (1.0 - 0.02 * blur_f) + 2.0 * blur_f).min(255.0);
            } else {
                cr = (cr * (1.0 - 0.03 * blur_f) + 7.0 * blur_f).min(255.0);
                g = (g * (1.0 - 0.02 * blur_f) + 8.0 * blur_f).min(255.0);
                b = (b * (1.0 - 0.01 * blur_f) + 10.0 * blur_f).min(255.0);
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

            // Dual opposing Apple Liquid Glass specular Fresnel rim highlights (scaled smoothly
            // from subtle flat border at low blur to full liquid glass specular arcs at high blur).
            if edge_depth < 2.2 {
                let rim_band_cov = (1.0 - ((edge_depth - 0.55).max(0.0) / 1.35)).clamp(0.0, 1.0);
                let dot_l = nx * lx + ny * ly;
                let spec_top = dot_l.max(0.0).powf(1.3);
                let spec_bot = (-dot_l).max(0.0).powf(1.75) * 0.62;
                let flat_rim = opacity * if dark { 0.16 } else { 0.12 };
                let glass_rim = (if dark { 0.18 } else { 0.24 }) + 0.62 * spec_top + 0.42 * spec_bot;
                let rim_strength = flat_rim + (glass_rim - flat_rim) * rim_ramp;
                let rim_alpha = (rim_band_cov * rim_strength).clamp(0.0, 0.92);
                if rim_alpha > 0.001 {
                    let inv_r = 1.0 - rim_alpha;
                    let rim_c = if dark || rim_ramp > 0.25 { 255.0 } else { 26.0 };
                    cr = cr * inv_r + rim_c * rim_alpha;
                    g = g * inv_r + rim_c * rim_alpha;
                    b = b * inv_r + rim_c * rim_alpha;
                }
            }

            // Razor-thin outer dark contrast hairline so glass silhouette pops on pure white pages.
            let inner_edge = (-0.25 - dist).clamp(0.0, 1.0);
            let outer_hair = (outer_cov - inner_edge).clamp(0.0, 1.0);
            if outer_hair > 0.001 {
                let dark_k = outer_hair * (if dark { 0.26 } else { 0.16 }) * rim_ramp;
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

/// Produce a vibrant Gaussian-blurred & subtly capsule-refracted BGRA8 backdrop (`width × height`)
/// sized for Eqho's floating dictation pill, ready to pass into
/// `eqho_core::pillfx::render_premul_bgra_with_backdrop` in both Dark and Light themes.
pub(crate) fn render_pill_glass_backdrop(
    dst_bgra: &mut Vec<u8>,
    scratch: &mut LiquidGlassScratch,
    backdrop_bgra: &[u8],
    pad: u32,
    width: u32,
    height: u32,
    dark_theme: bool,
) {
    let w = width.max(1);
    let h = height.max(1);
    let out_len = (w as usize) * (h as usize) * 4;
    dst_bgra.resize(out_len, 0);

    let bw = w + pad * 2;
    let bh = h + pad * 2;
    let expected = (bw as usize) * (bh as usize) * 4;
    if backdrop_bgra.len() < expected {
        dst_bgra.fill(0);
        return;
    }

    let max_r = (pad as usize).saturating_sub(2).clamp(1, 12);
    let blur_r = ((h as usize) / 4).clamp(4, 9).min(max_r);
    scratch.blur_a.resize(expected, 0);
    scratch.blur_b.resize(expected, 0);
    box_blur_3pass(
        backdrop_bgra,
        &mut scratch.blur_a,
        &mut scratch.blur_b,
        bw as usize,
        bh as usize,
        blur_r,
    );

    let blurred = &scratch.blur_a;
    let hw = (w as f32) * 0.5;
    let hh = (h as f32) * 0.5;
    let radius = hh;
    let rim_band = (hh * 0.55).clamp(4.0, 12.0);
    let pad_f = pad as f32;
    let bw_i = bw as i32;
    let bh_i = bh as i32;
    let sat = 1.36_f32;

    for py in 0..h {
        let fy = (py as f32) + 0.5 - hh;
        let sy_base = (py as f32) + pad_f;
        let row_out = (py as usize) * (w as usize) * 4;
        for px in 0..w {
            let fx = (px as f32) + 0.5 - hw;
            let (dist, nx, ny) = sdf_and_normal_rounded_box(fx, fy, hw, hh, radius);
            let edge_depth = (-dist).max(0.0);
            let t_edge = (1.0 - (edge_depth / rim_band).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let meniscus = t_edge * t_edge * (3.0 - 2.0 * t_edge);
            let bend = meniscus * 6.0;
            let disp = meniscus * 1.1;

            let (_, _, mut cr) = sample_bilinear_bgr(
                blurred,
                bw_i,
                bh_i,
                (px as f32) + pad_f - nx * (bend + disp),
                sy_base - ny * (bend + disp),
            );
            let (_, mut g, _) = sample_bilinear_bgr(
                blurred,
                bw_i,
                bh_i,
                (px as f32) + pad_f - nx * bend,
                sy_base - ny * bend,
            );
            let (mut b, _, _) = sample_bilinear_bgr(
                blurred,
                bw_i,
                bh_i,
                (px as f32) + pad_f - nx * (bend - disp),
                sy_base - ny * (bend - disp),
            );

            // Vibrant luminous glass color lift so both dark and light pills glow cleanly.
            let luma = 0.2126 * cr + 0.7152 * g + 0.0722 * b;
            cr = (luma + (cr - luma) * sat).clamp(0.0, 255.0);
            g = (luma + (g - luma) * sat).clamp(0.0, 255.0);
            b = (luma + (b - luma) * sat).clamp(0.0, 255.0);
            if !dark_theme {
                cr = (cr * 0.96 + 12.0).min(255.0);
                g = (g * 0.97 + 12.0).min(255.0);
                b = (b * 0.98 + 14.0).min(255.0);
            }

            let out_idx = row_out + (px as usize) * 4;
            dst_bgra[out_idx] = b.round().clamp(0.0, 255.0) as u8;
            dst_bgra[out_idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            dst_bgra[out_idx + 2] = cr.round().clamp(0.0, 255.0) as u8;
            dst_bgra[out_idx + 3] = 255;
        }
    }
}

/// Linearly blend `dst` in-place from `raw` toward `dst` by factor `t` (`0.0..=1.0`).
fn lerp_bgra_in_place(raw: &[u8], dst: &mut [u8], t: f32) {
    let k = (t.clamp(0.0, 1.0) * 256.0).round() as u32;
    let inv = 256 - k;
    for (r_px, d_px) in raw.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
        d_px[0] = ((u32::from(r_px[0]) * inv + u32::from(d_px[0]) * k + 128) >> 8) as u8;
        d_px[1] = ((u32::from(r_px[1]) * inv + u32::from(d_px[1]) * k + 128) >> 8) as u8;
        d_px[2] = ((u32::from(r_px[2]) * inv + u32::from(d_px[2]) * k + 128) >> 8) as u8;
        d_px[3] = 255;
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

/// Fast O(W*H) 1-pass separable box blur for whisper-light low-percentage frost; output in `a`.
fn box_blur_1pass(src: &[u8], a: &mut [u8], b: &mut [u8], w: usize, h: usize, radius: usize) {
    box_blur_h(src, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
}

/// Fast O(W*H) 2-pass separable box blur; output in `a`.
fn box_blur_2pass(src: &[u8], a: &mut [u8], b: &mut [u8], w: usize, h: usize, radius: usize) {
    box_blur_h(src, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
    box_blur_h(a, b, w, h, radius);
    box_blur_v(b, a, w, h, radius);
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
                let stripe = ((x / 10) % 2) as u8;
                let (r, g, b) = if stripe == 0 {
                    (245u8, 245u8, 250u8)
                } else {
                    (22u8, 28u8, 48u8)
                };
                bgra[idx] = b;
                bgra[idx + 1] = g;
                bgra[idx + 2] = r;
                bgra[idx + 3] = 255;
            }
        }
        bgra
    }

    fn interior_contrast(canvas: &PremulCanvas) -> f32 {
        let y = (canvas.height / 2) as usize;
        let x0 = (canvas.width / 4) as usize;
        let x1 = ((canvas.width * 3) / 4) as usize;
        let mut min_v = 255.0_f32;
        let mut max_v = 0.0_f32;
        for x in x0..x1 {
            let i = (y * (canvas.width as usize) + x) * 4;
            let l = 0.2126 * f32::from(canvas.pixels[i + 2])
                + 0.7152 * f32::from(canvas.pixels[i + 1])
                + 0.0722 * f32::from(canvas.pixels[i]);
            min_v = min_v.min(l);
            max_v = max_v.max(l);
        }
        max_v - min_v
    }

    fn striped_backdrop(w: u32, h: u32, stripe_w: u32) -> Vec<u8> {
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        for y in 0..h {
            for x in 0..w {
                let i = ((y as usize) * (w as usize) + (x as usize)) * 4;
                let bright = (x / stripe_w).is_multiple_of(2);
                bgra[i] = if bright { 235 } else { 24 };
                bgra[i + 1] = if bright { 225 } else { 32 };
                bgra[i + 2] = if bright { 240 } else { 40 };
                bgra[i + 3] = 255;
            }
        }
        bgra
    }

    #[test]
    fn liquid_glass_blur_is_strictly_gradual_from_low_to_high() {
        let w = 220u32;
        let h = 80u32;
        let pad = LIQUID_GLASS_PAD;
        let mut scratch = LiquidGlassScratch::default();

        // Fine 6px stripes (like desktop text strokes) verify the low-to-mid ramp: 5% -> 25% -> 50%.
        let fine_bg = striped_backdrop(w + pad * 2, h + pad * 2, 6);
        let mut fine_contrasts = Vec::new();
        for pct in [5u8, 25, 50] {
            let mut canvas = PremulCanvas::new(w, h);
            render_liquid_glass(
                &mut canvas,
                &mut scratch,
                &fine_bg,
                pad,
                w,
                h,
                LiquidGlassParams {
                    blur_pct: pct,
                    opacity: 0.20,
                    dark_theme: true,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            );
            assert_eq!(canvas.pixels[3], 0);
            fine_contrasts.push(interior_contrast(&canvas));
        }
        assert!(
            fine_contrasts[0] > fine_contrasts[1] + 5.0,
            "5% blur ({:.1}) must keep fine text sharper than 25% blur ({:.1})",
            fine_contrasts[0],
            fine_contrasts[1]
        );
        assert!(
            fine_contrasts[1] > fine_contrasts[2] + 40.0,
            "25% blur ({:.1}) must keep fine text visibly sharper than 50% blur ({:.1})",
            fine_contrasts[1],
            fine_contrasts[2]
        );

        // Broad 24px stripes (like icons/window chrome) verify the mid-to-high ramp: 50% -> 80% -> 100%.
        let broad_bg = striped_backdrop(w + pad * 2, h + pad * 2, 24);
        let mut broad_contrasts = Vec::new();
        for pct in [50u8, 80, 100] {
            let mut canvas = PremulCanvas::new(w, h);
            render_liquid_glass(
                &mut canvas,
                &mut scratch,
                &broad_bg,
                pad,
                w,
                h,
                LiquidGlassParams {
                    blur_pct: pct,
                    opacity: 0.20,
                    dark_theme: true,
                    radius: 16.0,
                    refraction_strength: 1.0,
                },
            );
            broad_contrasts.push(interior_contrast(&canvas));
        }
        assert!(
            broad_contrasts[0] > broad_contrasts[1] + 25.0,
            "50% blur ({:.1}) must stay visibly sharper than 80% blur ({:.1})",
            broad_contrasts[0],
            broad_contrasts[1]
        );
        assert!(
            broad_contrasts[1] > broad_contrasts[2] + 15.0,
            "80% blur ({:.1}) must stay visibly sharper than 100% blur ({:.1})",
            broad_contrasts[1],
            broad_contrasts[2]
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

    fn write_bmp(path: &std::path::Path, w: u32, h: u32, bgra: &[u8]) {
        let pixel_bytes = bgra.len() as u32;
        let file_size = 54 + pixel_bytes;
        let mut bmp = Vec::with_capacity(file_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&(w as i32).to_le_bytes());
        bmp.extend_from_slice(&(-(h as i32)).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&32u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&pixel_bytes.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(bgra);
        std::fs::write(path, bmp).unwrap();
    }

    #[test]
    fn liquid_glass_optional_visual_showcase_bmp() {
        let Some(dir) = std::env::var_os("EQHO_DUMP_SCREENSHOTS").map(std::path::PathBuf::from) else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();

        // 1. Progressive 5-step blur ramp (5%, 25%, 50%, 80%, 100%) over fine crisp dark/light grid.
        let total_w = 1040u32;
        let total_h = 280u32;
        let mut scene = vec![0u8; (total_w as usize) * (total_h as usize) * 4];
        for y in 0..total_h {
            let is_light = y >= total_h / 2;
            for x in 0..total_w {
                let u = (x as f32) / (total_w as f32);
                let (mut r, mut g, mut b) = if is_light {
                    (236.0 - 20.0 * u, 240.0, 250.0 - 15.0 * u)
                } else {
                    (18.0 + 38.0 * u, 24.0 + 46.0 * (1.0 - u), 44.0 + 78.0 * u)
                };
                if (x % 22) < 3 || (y % 20) < 2 {
                    let lc = if is_light { 34.0 } else { 232.0 };
                    r = r * 0.62 + lc * 0.38;
                    g = g * 0.62 + lc * 0.38;
                    b = b * 0.62 + lc * 0.38;
                }
                if ((x / 180) % 2) == 0 && (x % 180) > 65 && (x % 180) < 125 && (y % 140) > 40 && (y % 140) < 100 {
                    r = r * 0.3 + 56.0 * 0.7;
                    g = g * 0.3 + 148.0 * 0.7;
                    b = b * 0.3 + 255.0 * 0.7;
                }
                let idx = ((y * total_w + x) * 4) as usize;
                scene[idx] = b.clamp(0.0, 255.0) as u8;
                scene[idx + 1] = g.clamp(0.0, 255.0) as u8;
                scene[idx + 2] = r.clamp(0.0, 255.0) as u8;
                scene[idx + 3] = 255;
            }
        }

        let pad = LIQUID_GLASS_PAD;
        let card_w = 184u32;
        let card_h = 92u32;
        let mut scratch = LiquidGlassScratch::default();
        let mut card_canvas = PremulCanvas::new(card_w, card_h);
        let mut composite = scene.clone();

        for (row_idx, dark_theme) in [true, false].into_iter().enumerate() {
            let cy = if row_idx == 0 { 24u32 } else { 164u32 };
            for (col_idx, blur_pct) in [5u8, 25, 50, 80, 100].into_iter().enumerate() {
                let cx = 24 + (col_idx as u32) * 202;
                let bw = card_w + pad * 2;
                let bh = card_h + pad * 2;
                let mut crop = vec![0u8; (bw as usize) * (bh as usize) * 4];
                for y in 0..bh {
                    let sy = ((cy as i32) - (pad as i32) + (y as i32)).clamp(0, (total_h - 1) as i32) as u32;
                    for x in 0..bw {
                        let sx = ((cx as i32) - (pad as i32) + (x as i32)).clamp(0, (total_w - 1) as i32) as u32;
                        let si = ((sy * total_w + sx) * 4) as usize;
                        let di = ((y * bw + x) * 4) as usize;
                        crop[di..di + 4].copy_from_slice(&scene[si..si + 4]);
                    }
                }
                render_liquid_glass(
                    &mut card_canvas,
                    &mut scratch,
                    &crop,
                    pad,
                    card_w,
                    card_h,
                    LiquidGlassParams {
                        blur_pct,
                        opacity: 0.25,
                        dark_theme,
                        radius: 16.0,
                        refraction_strength: 1.0,
                    },
                );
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
        }
        write_bmp(&dir.join("17_liquid_glass_showcase.bmp"), total_w, total_h, &composite);

        // 2. Dark & Light floating pills with live blurred glass backdrop inside the capsule.
        let pw = 240u32;
        let ph = 44u32;
        let pill_scene_w = 560u32;
        let pill_scene_h = 180u32;
        let mut pill_scene = vec![0u8; (pill_scene_w as usize) * (pill_scene_h as usize) * 4];
        for y in 0..pill_scene_h {
            let is_light = y >= pill_scene_h / 2;
            for x in 0..pill_scene_w {
                let u = (x as f32) / (pill_scene_w as f32);
                let (mut r, mut g, mut b) = if is_light {
                    (238.0 - 18.0 * u, 242.0, 250.0 - 12.0 * u)
                } else {
                    (20.0 + 44.0 * u, 22.0 + 36.0 * (1.0 - u), 48.0 + 70.0 * u)
                };
                if (x % 24) < 3 || (y % 20) < 2 {
                    let lc = if is_light { 36.0 } else { 228.0 };
                    r = r * 0.65 + lc * 0.35;
                    g = g * 0.65 + lc * 0.35;
                    b = b * 0.65 + lc * 0.35;
                }
                let dx = (x as f32) - 210.0;
                let dy = ((y % 90) as f32) - 45.0;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 50.0 {
                    let k = (1.0 - d / 50.0) * 0.85;
                    r = r * (1.0 - k) + 245.0 * k;
                    g = g * (1.0 - k) + 92.0 * k;
                    b = b * (1.0 - k) + 148.0 * k;
                }
                let idx = ((y * pill_scene_w + x) * 4) as usize;
                pill_scene[idx] = b.clamp(0.0, 255.0) as u8;
                pill_scene[idx + 1] = g.clamp(0.0, 255.0) as u8;
                pill_scene[idx + 2] = r.clamp(0.0, 255.0) as u8;
                pill_scene[idx + 3] = 255;
            }
        }
        let mut pill_comp = pill_scene.clone();
        let mut pill_bg = Vec::new();
        for (row_idx, dark_theme) in [true, false].into_iter().enumerate() {
            let cy = if row_idx == 0 { 23u32 } else { 113u32 };
            let cx = 160u32;
            let bw = pw + pad * 2;
            let bh = ph + pad * 2;
            let mut crop = vec![0u8; (bw as usize) * (bh as usize) * 4];
            for y in 0..bh {
                let sy = ((cy as i32) - (pad as i32) + (y as i32)).clamp(0, (pill_scene_h - 1) as i32) as u32;
                for x in 0..bw {
                    let sx = ((cx as i32) - (pad as i32) + (x as i32)).clamp(0, (pill_scene_w - 1) as i32) as u32;
                    let si = ((sy * pill_scene_w + sx) * 4) as usize;
                    let di = ((y * bw + x) * 4) as usize;
                    crop[di..di + 4].copy_from_slice(&pill_scene[si..si + 4]);
                }
            }
            render_pill_glass_backdrop(&mut pill_bg, &mut scratch, &crop, pad, pw, ph, dark_theme);
            let pill_px = eqho_core::pillfx::render_premul_bgra_with_backdrop(
                pw,
                ph,
                2.35,
                0.70,
                if dark_theme { 0.0 } else { 1.0 },
                1.0,
                Some((0.72, 0.55, 2.1)),
                Some(&pill_bg),
            );
            for y in 0..ph {
                for x in 0..pw {
                    let si = ((y * pw + x) * 4) as usize;
                    let a = f32::from(pill_px[si + 3]) / 255.0;
                    if a <= 0.001 {
                        continue;
                    }
                    let inv = 1.0 - a;
                    let di = (((cy + y) * pill_scene_w + (cx + x)) * 4) as usize;
                    for c in 0..3 {
                        let v = f32::from(pill_px[si + c]) + f32::from(pill_comp[di + c]) * inv;
                        pill_comp[di + c] = v.round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
        write_bmp(&dir.join("18_pill_glass_showcase.bmp"), pill_scene_w, pill_scene_h, &pill_comp);
    }
}
