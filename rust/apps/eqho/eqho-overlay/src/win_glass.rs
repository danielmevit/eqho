//! Live zero-flicker Win32 desktop backdrop capture behind non-activating overlay windows.
//!
//! Why capture + software Apple Liquid Glass instead of DWM `HostBackdropBrush` / Acrylic?
//! 1. On Windows 11, DWM ties `HostBackdropBrush` and `ACCENT_ENABLE_ACRYLICBLURBEHIND` to window
//!    foreground activation state — a `WS_EX_NOACTIVATE` overlay can never become the active
//!    foreground window, causing Windows 11 to silently drop native backdrop blur.
//! 2. `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` (Windows 10 2004+ and all Windows 11
//!    builds) renders the overlay normally on the physical monitor while omitting it from DWM screen
//!    capture, so `BitBlt(GetDC(None))` returns the exact live desktop pixels directly behind our
//!    panel in ~0.5 ms with zero hiding and zero flicker — enabling true Apple Liquid Glass
//!    Gaussian blur, curved meniscus lens refraction, prismatic rim dispersion, and specular arcs.

use std::ffi::c_void;
use std::ptr::null_mut;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC,
    SRCCOPY, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

use crate::pure::OverlayRect;

/// Mark `hwnd` as excluded from DWM screen captures (`WDA_EXCLUDEFROMCAPTURE`) so `BitBlt` from
/// the screen DC samples the real live desktop underneath without hiding or flickering `hwnd`.
///
/// Returns `true` if Windows accepted the requested display affinity.
pub(crate) fn set_capture_excluded(hwnd: HWND, excluded: bool) -> bool {
    let affinity = if excluded {
        WDA_EXCLUDEFROMCAPTURE
    } else {
        WDA_NONE
    };
    // SAFETY: `hwnd` is a valid top-level window owned by this process.
    unsafe { SetWindowDisplayAffinity(hwnd, affinity) }.is_ok()
}

/// Reusable top-down 32-bit BGRA8 capture surface for grabbing the live padded desktop strip
/// behind a floating overlay card.
pub(crate) struct BackdropCapture {
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    width: u32,
    height: u32,
}

impl BackdropCapture {
    pub(crate) fn new() -> Self {
        Self {
            mem_dc: HDC::default(),
            bitmap: HBITMAP::default(),
            old_obj: HGDIOBJ::default(),
            bits: null_mut(),
            width: 0,
            height: 0,
        }
    }

    fn ensure_size(&mut self, width: u32, height: u32) -> bool {
        let w = width.max(1);
        let h = height.max(1);
        if !self.bits.is_null() && self.width == w && self.height == h {
            return true;
        }
        self.destroy();

        // SAFETY: Creating a compatible memory DC and top-down 32-bit DIB section.
        unsafe {
            let screen_dc = GetDC(None);
            let mem_dc = CreateCompatibleDC(Some(screen_dc));
            let _ = ReleaseDC(None, screen_dc);
            if mem_dc.is_invalid() {
                return false;
            }

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32), // top-down BGRA8
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut bits: *mut c_void = null_mut();
            let bitmap = match CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            {
                Ok(bmp) if !bmp.is_invalid() && !bits.is_null() => bmp,
                _ => {
                    let _ = DeleteDC(mem_dc);
                    return false;
                }
            };
            let old_obj = SelectObject(mem_dc, bitmap.into());
            self.mem_dc = mem_dc;
            self.bitmap = bitmap;
            self.old_obj = old_obj;
            self.bits = bits.cast::<u8>();
            self.width = w;
            self.height = h;
            true
        }
    }

    /// Capture the padded live desktop rectangle `[rect.x - pad, rect.y - pad]` of size
    /// `(rect.width + 2*pad) × (rect.height + 2*pad)` into our reusable BGRA8 DIB.
    ///
    /// Edge pixels that extend outside the virtual desktop are clamped cleanly from the nearest
    /// on-screen pixel so blur & refraction near monitor borders never bleed black.
    pub(crate) fn capture_padded(&mut self, rect: OverlayRect, pad: u32) -> Option<&[u8]> {
        let cap_w = rect.width.saturating_add(pad.saturating_mul(2)).max(1);
        let cap_h = rect.height.saturating_add(pad.saturating_mul(2)).max(1);
        if !self.ensure_size(cap_w, cap_h) {
            return None;
        }

        let cap_x = rect.x.saturating_sub(pad as i32);
        let cap_y = rect.y.saturating_sub(pad as i32);

        // SAFETY: Querying virtual screen bounds and blitting desktop pixels into our DIB.
        let (vx, vy, vw, vh) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
                GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
            )
        };
        let v_right = vx.saturating_add(vw);
        let v_bottom = vy.saturating_add(vh);

        let src_x0 = cap_x.max(vx);
        let src_y0 = cap_y.max(vy);
        let src_x1 = cap_x.saturating_add(cap_w as i32).min(v_right);
        let src_y1 = cap_y.saturating_add(cap_h as i32).min(v_bottom);
        let copy_w = src_x1 - src_x0;
        let copy_h = src_y1 - src_y0;
        if copy_w <= 0 || copy_h <= 0 {
            return None;
        }

        let dst_x0 = (src_x0 - cap_x) as usize;
        let dst_y0 = (src_y0 - cap_y) as usize;

        // SAFETY: Blitting on-screen intersection from screen DC into valid top-down DIB.
        let blitted = unsafe {
            let screen_dc = GetDC(None);
            let ok = BitBlt(
                self.mem_dc,
                dst_x0 as i32,
                dst_y0 as i32,
                copy_w,
                copy_h,
                Some(screen_dc),
                src_x0,
                src_y0,
                SRCCOPY,
            )
            .is_ok();
            let _ = GdiFlush();
            let _ = ReleaseDC(None, screen_dc);
            ok
        };
        if !blitted {
            return None;
        }

        let len = (cap_w as usize) * (cap_h as usize) * 4;
        // SAFETY: `self.bits` points to `cap_w * cap_h * 4` valid bytes owned by `self.bitmap`.
        let slice = unsafe { std::slice::from_raw_parts_mut(self.bits, len) };

        let cw = cap_w as usize;
        let ch = cap_h as usize;
        let valid_x_end = (dst_x0 + copy_w as usize).min(cw);
        let valid_y_end = (dst_y0 + copy_h as usize).min(ch);
        if dst_x0 > 0 || valid_x_end < cw {
            for y in dst_y0..valid_y_end {
                let row = y * cw * 4;
                if dst_x0 > 0 {
                    let src_px = [
                        slice[row + dst_x0 * 4],
                        slice[row + dst_x0 * 4 + 1],
                        slice[row + dst_x0 * 4 + 2],
                        255,
                    ];
                    for x in 0..dst_x0 {
                        slice[row + x * 4..row + x * 4 + 4].copy_from_slice(&src_px);
                    }
                }
                if valid_x_end < cw && valid_x_end > 0 {
                    let last = valid_x_end - 1;
                    let src_px = [
                        slice[row + last * 4],
                        slice[row + last * 4 + 1],
                        slice[row + last * 4 + 2],
                        255,
                    ];
                    for x in valid_x_end..cw {
                        slice[row + x * 4..row + x * 4 + 4].copy_from_slice(&src_px);
                    }
                }
            }
        }
        if dst_y0 > 0 && dst_y0 < ch {
            let stride = cw * 4;
            let src_row_start = dst_y0 * stride;
            for y in 0..dst_y0 {
                let dst_row_start = y * stride;
                slice.copy_within(src_row_start..src_row_start + stride, dst_row_start);
            }
        }
        if valid_y_end < ch && valid_y_end > 0 {
            let stride = cw * 4;
            let src_row_start = (valid_y_end - 1) * stride;
            for y in valid_y_end..ch {
                let dst_row_start = y * stride;
                slice.copy_within(src_row_start..src_row_start + stride, dst_row_start);
            }
        }

        Some(slice)
    }

    fn destroy(&mut self) {
        if !self.mem_dc.is_invalid() {
            // SAFETY: Restoring original GDI object and deleting owned bitmap and DC.
            unsafe {
                if !self.old_obj.is_invalid() {
                    let _ = SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.bitmap.is_invalid() {
                    let _ = DeleteObject(self.bitmap.into());
                }
                let _ = DeleteDC(self.mem_dc);
            }
        }
        self.mem_dc = HDC::default();
        self.bitmap = HBITMAP::default();
        self.old_obj = HGDIOBJ::default();
        self.bits = null_mut();
        self.width = 0;
        self.height = 0;
    }
}

impl Drop for BackdropCapture {
    fn drop(&mut self) {
        self.destroy();
    }
}
