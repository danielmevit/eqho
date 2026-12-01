//! Pure viewmodel helpers converting `eqho-core` domain state into Slint UI models.

use std::collections::BTreeMap;

use eqho_core::history::{TranscriptEntry, format_timestamp_local, local_day_ordinal};
use eqho_core::modelpick::{
    HardwareClass, HardwareSpecs, HardwareTier, recommend_english_model_for_specs,
    recommend_model_for_specs, recommend_multilingual_model_for_specs,
};
use eqho_core::modelstore::{MODELS, model_info};
use eqho_core::settings::{
    HISTORY_TRASH_OPTIONS, LANGUAGE_TIERS, OVERLAY_FONT_FAMILIES, OVERLAY_FONT_STYLES,
    OVERLAY_MONITORS, OVERLAY_POSITIONS, OverlayPreset, Settings, VOLUME_DUCK_OPTIONS,
    is_english_only_model, normalize_overlay_font_family, normalize_overlay_font_style,
    normalize_overlay_subtitle_style, supported_language_name,
};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::flags::flag_image_for_language;
use crate::{
    DashboardWindow, HistoryRowItem, LanguageOption, ModelCardItem, OnboardingModelOption,
    QualityOption, Theme,
};

const UI_SCALE_LEVELS: [f64; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];
const THEME_MODES: [&str; 3] = ["light", "dark", "system"];

/// Ordered 4-tier plain-English Quality mapping for English (`en`).
pub const QUALITY_TIERS_EN: [(&str, &str, &str); 4] = [
    ("small.en-q5", "Fast", "Fastest · runs smoothly on any CPU"),
    ("distil-small.en", "Balanced", "Quick & accurate for everyday dictation"),
    ("distil-medium.en", "High", "Sharper accuracy · great on mid-range GPUs"),
    ("distil-large-v3", "Best", "Highest English accuracy · best on GPU"),
];

/// Ordered 4-tier plain-English Quality mapping for Multilingual (`!= "en"`) on GPU PCs/engines,
/// matching all 4 Multilingual GPU models 1-to-1.
pub const QUALITY_TIERS_MULTI_GPU: [(&str, &str, &str); 4] = [
    ("large-v3-turbo-q5", "Fast", "Compact & fast · ideal for 4 GB+ GPUs"),
    ("medium", "Balanced", "Classic full-precision multilingual"),
    ("large-v3-turbo", "High", "Near-top accuracy & speed · best for 6 GB+ GPUs"),
    ("large-v3", "Best", "Maximum multilingual accuracy · 8 GB+ GPUs"),
];

/// Ordered 3-tier plain-English Quality mapping for Multilingual (`!= "en"`) on CPU-only PCs/engines.
pub const QUALITY_TIERS_MULTI_CPU: [(&str, &str, &str); 3] = [
    ("base-q5", "Fast", "Ultra-light 60 MB · runs on any older CPU"),
    ("small-q5", "Balanced", "Best CPU speed & accuracy · quantized multilingual"),
    ("small", "High", "Full-precision multilingual for strong CPUs"),
];

/// Backward-compatible alias for Multilingual GPU tiers.
pub const QUALITY_TIERS_MULTI: [(&str, &str, &str); 4] = QUALITY_TIERS_MULTI_GPU;

/// Determine whether the active inference engine + hardware uses GPU (`true`) or CPU (`false`).
#[must_use]
pub fn effective_uses_gpu(engine_backend: &str, specs: HardwareSpecs) -> bool {
    match engine_backend.trim().to_ascii_lowercase().as_str() {
        "cpu" => false,
        "vulkan" | "gpu" | "metal" => true,
        _ => specs.gpu_vram_mb > 0,
    }
}

/// Return the hardware-aware Quality tier slice matching `lang` and GPU/CPU hardware.
#[must_use]
pub fn quality_tiers_for_language_and_hardware(
    lang: &str,
    use_gpu: bool,
) -> &'static [(&'static str, &'static str, &'static str)] {
    if lang.eq_ignore_ascii_case("en") {
        &QUALITY_TIERS_EN
    } else if use_gpu {
        &QUALITY_TIERS_MULTI_GPU
    } else {
        &QUALITY_TIERS_MULTI_CPU
    }
}

/// Return the 4-tier quality table matching `lang` (GPU default).
#[must_use]
pub fn quality_tiers_for_language(lang: &str) -> &'static [(&'static str, &'static str, &'static str); 4] {
    if lang.eq_ignore_ascii_case("en") {
        &QUALITY_TIERS_EN
    } else {
        &QUALITY_TIERS_MULTI_GPU
    }
}

/// Resolve the Whisper model key for Quality dropdown index `tier_idx` under `lang` & GPU/CPU mode.
#[must_use]
pub fn quality_tier_model_key_for_hardware(lang: &str, tier_idx: i32, use_gpu: bool) -> &'static str {
    let tiers = quality_tiers_for_language_and_hardware(lang, use_gpu);
    let max_idx = tiers.len().saturating_sub(1);
    let idx = (tier_idx.max(0) as usize).min(max_idx);
    tiers[idx].0
}

/// Resolve the Whisper model key for Quality dropdown index `tier_idx` (`0..=3`) under `lang` (GPU default).
#[must_use]
pub fn quality_tier_model_key(lang: &str, tier_idx: i32) -> &'static str {
    quality_tier_model_key_for_hardware(lang, tier_idx, true)
}

/// Map any active Whisper `model_key` to its corresponding Quality index under `lang` & GPU/CPU mode.
#[must_use]
pub fn quality_tier_index_for_model_and_hardware(
    lang: &str,
    model_key: &str,
    use_gpu: bool,
) -> i32 {
    let tiers = quality_tiers_for_language_and_hardware(lang, use_gpu);
    if let Some(pos) = tiers.iter().position(|(k, _, _)| *k == model_key) {
        return pos as i32;
    }
    let max_idx = tiers.len().saturating_sub(1) as i32;
    let fallback = match model_key {
        "tiny" | "base" | "base-q5" | "small.en-q5" => 0,
        "small-q5" | "distil-small.en" | "medium" => 1,
        "small" | "large-v3-turbo-q5" | "distil-medium.en" | "large-v3-turbo" => 2,
        "large-v3" | "distil-large-v3" => 3,
        _ => 1,
    };
    fallback.min(max_idx)
}

/// Map any active Whisper `model_key` to its corresponding `0..=3` Quality index under `lang` (GPU default).
#[must_use]
pub fn quality_tier_index_for_model(lang: &str, model_key: &str) -> i32 {
    quality_tier_index_for_model_and_hardware(lang, model_key, true)
}

/// Return the General Quality tier label (`"Fast"`, `"Balanced"`, `"High"`, `"Best"`) linked to
/// `model_key` for the user's current hardware mode, or `""` for models outside that tier set.
#[must_use]
pub fn model_quality_tier_for_hardware(model_key: &str, use_gpu: bool) -> &'static str {
    match model_key {
        "small.en-q5" => "Fast",
        "distil-small.en" => "Balanced",
        "distil-medium.en" => "High",
        "distil-large-v3" => "Best",
        "large-v3-turbo-q5" if use_gpu => "Fast",
        "medium" if use_gpu => "Balanced",
        "large-v3-turbo" if use_gpu => "High",
        "large-v3" if use_gpu => "Best",
        "base-q5" if !use_gpu => "Fast",
        "small-q5" if !use_gpu => "Balanced",
        "small" if !use_gpu => "High",
        _ => "",
    }
}

/// Return the General Quality tier label (`"Fast"`, `"Balanced"`, `"High"`, `"Best"`) linked to
/// `model_key` (GPU default).
#[must_use]
pub fn model_quality_tier(model_key: &str) -> &'static str {
    model_quality_tier_for_hardware(model_key, true)
}

/// Classify a speech model into GPU-first (`true`) vs CPU-friendly (`false`) along with a plain
/// hover explanation for the Models tab hardware icon.
#[must_use]
pub fn model_hardware_meta(model_key: &str) -> (bool, &'static str) {
    match model_key {
        "distil-large-v3" => (true, "GPU model — fastest on a 6 GB+ dedicated graphics card"),
        "distil-medium.en" => (true, "GPU model — smooth on a 4 GB+ dedicated graphics card"),
        "large-v3-turbo" => (true, "GPU model — fastest on a 6 GB+ dedicated graphics card"),
        "large-v3-turbo-q5" => (true, "GPU model — compact quantized fit for 4 GB+ GPUs"),
        "medium" => (true, "GPU model — classic full-precision Whisper Medium"),
        "large-v3" => (true, "GPU model — largest Whisper model (8 GB+ VRAM recommended)"),
        "distil-small.en" => (false, "CPU model — runs smoothly on processor or GPU"),
        "small.en-q5" => (false, "CPU model — quantized English tuned for fast processor speed"),
        "small-q5" => (false, "CPU model — quantized multilingual tuned for fast CPU speed"),
        "base-q5" => (false, "CPU model — ultra-lightweight for any laptop or older CPU"),
        "small" => (false, "CPU model — standard full-precision multilingual"),
        "base" => (false, "CPU model — lightweight standard multilingual"),
        "tiny" => (false, "CPU model — smallest, fastest multilingual model"),
        _ => (false, "CPU model — runs on standard processors"),
    }
}

/// View-model state for the General tab's language-linked Quality dropdown & inline download status.
#[derive(Debug, Clone, PartialEq)]
pub struct QualityPickerState {
    pub options: Vec<QualityOption>,
    pub current_index: i32,
    pub detail_text: String,
    pub is_downloading: bool,
    pub download_progress: f32,
    pub has_error: bool,
}

/// Build the General tab Quality dropdown items, selection index, and compact model caption
/// synchronized with the current language, hardware/engine mode, active model, cached files, and download state.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn build_quality_picker_state_for_engine(
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    download_progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    specs: HardwareSpecs,
    engine_backend: &str,
) -> QualityPickerState {
    let use_gpu = effective_uses_gpu(engine_backend, specs);
    let tiers = quality_tiers_for_language_and_hardware(lang, use_gpu);
    let eff_specs = if use_gpu {
        specs
    } else {
        HardwareSpecs {
            gpu_vram_mb: 0,
            ..specs
        }
    };
    let recommended = if lang.eq_ignore_ascii_case("en") {
        recommend_english_model_for_specs(eff_specs).unwrap_or("small.en-q5")
    } else {
        recommend_multilingual_model_for_specs(eff_specs)
    };

    let options: Vec<QualityOption> = tiers
        .iter()
        .map(|&(key, tier_name, _)| {
            let is_cached = cached_keys.contains(&key);
            let is_downloading = downloading_key == Some(key) && !is_cached;
            QualityOption {
                label: tier_name.into(),
                is_recommended: key == recommended,
                is_cached,
                is_downloading,
            }
        })
        .collect();

    // If a tier for this language is actively downloading, reflect that tier in the dropdown so
    // clicking an un-downloaded tier stays selected while showing inline progress + Cancel.
    let active_tier_download = downloading_key
        .and_then(|dk| tiers.iter().position(|(k, _, _)| *k == dk).map(|pos| (pos, dk)));
    let active_tier_error = error_key
        .and_then(|ek| tiers.iter().position(|(k, _, _)| *k == ek).map(|pos| (pos, ek)));

    let (current_index, shown_key) = if let Some((pos, dk)) = active_tier_download {
        (pos as i32, dk)
    } else if let Some((pos, ek)) = active_tier_error {
        (pos as i32, ek)
    } else {
        let idx = quality_tier_index_for_model_and_hardware(lang, selected_key, use_gpu);
        (idx, tiers[idx as usize].0)
    };

    let is_downloading = active_tier_download.is_some();
    let has_error = !is_downloading && active_tier_error.is_some();

    let detail_text = if is_downloading {
        let name = model_short_name(shown_key);
        if download_detail.trim().is_empty() {
            format!("Downloading {name}…")
        } else {
            format!("{name} · {download_detail}")
        }
    } else if has_error {
        format!(
            "Couldn't download {} — pick again to retry",
            model_short_name(shown_key)
        )
    } else if loading_key == Some(selected_key) {
        format!("Loading {}…", model_short_name(selected_key))
    } else if tiers.iter().any(|(k, _, _)| *k == selected_key) {
        if cached_keys.contains(&selected_key) {
            format!("Using {}", model_short_name(selected_key))
        } else {
            format!("{} · downloads on select", model_short_name(selected_key))
        }
    } else {
        format!("Using {}", model_short_name(selected_key))
    };

    QualityPickerState {
        options,
        current_index,
        detail_text,
        is_downloading,
        download_progress: if is_downloading {
            download_progress.clamp(0.0, 1.0)
        } else {
            0.0
        },
        has_error,
    }
}

/// Build the General tab Quality dropdown items (using Auto engine backend).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn build_quality_picker_state(
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    download_progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    specs: HardwareSpecs,
) -> QualityPickerState {
    build_quality_picker_state_for_engine(
        lang,
        selected_key,
        cached_keys,
        downloading_key,
        loading_key,
        download_progress,
        download_detail,
        error_key,
        specs,
        "auto",
    )
}

/// Sync the General tab Quality dropdown & inline download status on `DashboardWindow`
/// for an explicit engine backend (`"auto"`, `"vulkan"`, or `"cpu"`).
#[allow(clippy::too_many_arguments)]
pub fn sync_quality_picker_to_window_for_engine(
    window: &DashboardWindow,
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    download_progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    specs: HardwareSpecs,
    engine_backend: &str,
) {
    let q = build_quality_picker_state_for_engine(
        lang,
        selected_key,
        cached_keys,
        downloading_key,
        loading_key,
        download_progress,
        download_detail,
        error_key,
        specs,
        engine_backend,
    );
    window.set_quality_options(ModelRc::new(VecModel::from(q.options)));
    window.set_quality_index(q.current_index);
    window.set_quality_detail(q.detail_text.into());
    window.set_quality_downloading(q.is_downloading);
    window.set_quality_download_progress(q.download_progress);
    window.set_quality_has_error(q.has_error);
}

/// Sync the General tab Quality dropdown & inline download status on `DashboardWindow` (Auto engine).
#[allow(clippy::too_many_arguments)]
pub fn sync_quality_picker_to_window(
    window: &DashboardWindow,
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    download_progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    specs: HardwareSpecs,
) {
    sync_quality_picker_to_window_for_engine(
        window,
        lang,
        selected_key,
        cached_keys,
        downloading_key,
        loading_key,
        download_progress,
        download_detail,
        error_key,
        specs,
        "auto",
    );
}

/// Extract the short display name from a model's full label (e.g. `"Distil Large v3"`).
pub fn model_short_name(model_key: &str) -> String {
    model_info(model_key)
        .map(|m| m.label.split(" (").next().unwrap_or(m.label).to_owned())
        .unwrap_or_else(|| model_key.to_owned())
}

/// Format a model size in megabytes as `"1.5 GB"` or `"330 MB"`.
pub fn model_size_label(size_mb: u64) -> String {
    if size_mb >= 1000 {
        format!("{:.1} GB", size_mb as f64 / 1000.0)
    } else {
        format!("{size_mb} MB")
    }
}

/// Hardware summary banner text for the Models tab, reflecting real probed PC specs.
pub fn hardware_summary_for_specs(specs: HardwareSpecs, gpu_name: Option<&str>) -> String {
    let vram_gb = (specs.gpu_vram_mb as f64) / 1024.0;
    let ram_str = specs
        .available_ram_mb
        .map(|mb| format!(" · {:.0} GB RAM available", (mb as f64) / 1024.0))
        .unwrap_or_default();
    let gpu_label = gpu_name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or("Graphics card");

    match specs.tier() {
        HardwareTier::GpuHigh => format!(
            "Detected: {gpu_label} ({vram_gb:.0} GB VRAM) — full GPU models run fast on this PC."
        ),
        HardwareTier::GpuMid => format!(
            "Detected: {gpu_label} ({vram_gb:.1} GB VRAM) — balanced quantized GPU models fit best here."
        ),
        HardwareTier::GpuEntry => format!(
            "Detected: {gpu_label} ({vram_gb:.1} GB VRAM) — compact quantized models fit best here."
        ),
        HardwareTier::CpuFast => {
            let simd = if specs.cpu_fast_simd { " · fast SIMD" } else { "" };
            format!(
                "Detected: {} CPU threads{simd}{ram_str} — smaller quantized models run fastest here.",
                specs.cpu_threads
            )
        }
        HardwareTier::CpuLight => format!(
            "Detected: {} CPU threads{ram_str} — ultra-lightweight Base Q5 is recommended for smooth dictation.",
            specs.cpu_threads
        ),
    }
}

/// Hardware summary banner text for the Models tab (coarse [`HardwareClass`] wrapper).
pub fn hardware_summary_text(hw: HardwareClass) -> String {
    match hw {
        HardwareClass::Gpu => "On this PC, speech models run on your graphics card.".to_owned(),
        HardwareClass::Cpu => {
            "On this PC, speech models run on the processor — the smaller models are much faster here."
                .to_owned()
        }
    }
}

/// Build Slint `ModelCardItem` rows for all supported Whisper models using real probed PC specs.
#[allow(clippy::too_many_arguments)]
pub fn build_model_cards_for_specs(
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    specs: HardwareSpecs,
    _lang: &str,
) -> Vec<ModelCardItem> {
    let rec_en = recommend_english_model_for_specs(specs);
    let rec_ml = recommend_multilingual_model_for_specs(specs);
    MODELS
        .iter()
        .map(|m| {
            let is_cached = cached_keys.contains(&m.key);
            let is_downloading = downloading_key == Some(m.key) && !is_cached;
            let is_loading = loading_key == Some(m.key) && is_cached && !is_downloading;
            // A model can never appear simultaneously active/selected and still downloading or missing.
            let is_selected = m.key == selected_key && is_cached && !is_downloading;
            let has_error = error_key == Some(m.key) && !is_cached;

            let status_text = if has_error {
                "Failed"
            } else if is_downloading {
                "Downloading…"
            } else if is_loading {
                "Loading…"
            } else if is_selected {
                "Active"
            } else if is_cached {
                "Ready"
            } else {
                "Not downloaded"
            };

            let card_progress = if is_downloading {
                progress.clamp(0.0, 1.0)
            } else if is_cached {
                1.0
            } else {
                0.0
            };

            let lang_kind = if m.english_only {
                "English"
            } else {
                "Multilingual"
            };
            let quality_tier = model_quality_tier_for_hardware(m.key, specs.gpu_vram_mb > 0);
            let (is_gpu_model, hardware_tooltip) = model_hardware_meta(m.key);
            let detail = if m.quantized {
                let q_tag = if is_gpu_model { "Q5 quantized" } else { "Q5 CPU-fast" };
                format!("{lang_kind} · {} · {q_tag}", model_size_label(m.size_mb))
            } else {
                format!("{lang_kind} · {}", model_size_label(m.size_mb))
            };
            let is_recommended = if m.english_only {
                rec_en == Some(m.key)
            } else {
                m.key == rec_ml
            };
            let recommendation = if is_recommended {
                "Recommended for this PC"
            } else {
                ""
            };
            let card_download_detail = if is_downloading { download_detail } else { "" };

            ModelCardItem {
                key: m.key.into(),
                name: model_short_name(m.key).into(),
                detail: detail.into(),
                recommendation: recommendation.into(),
                quality_tier: quality_tier.into(),
                is_gpu_model,
                hardware_tooltip: hardware_tooltip.into(),
                is_english_only: m.english_only,
                is_selected,
                is_cached,
                is_downloading,
                is_loading,
                has_error,
                progress: card_progress,
                status_text: status_text.into(),
                download_detail: card_download_detail.into(),
            }
        })
        .collect()
}

/// Build Slint `ModelCardItem` rows for all supported Whisper models.
#[allow(clippy::too_many_arguments)]
pub fn build_model_cards(
    selected_key: &str,
    cached_keys: &[&str],
    downloading_key: Option<&str>,
    loading_key: Option<&str>,
    progress: f32,
    download_detail: &str,
    error_key: Option<&str>,
    hw: HardwareClass,
    lang: &str,
) -> Vec<ModelCardItem> {
    build_model_cards_for_specs(
        selected_key,
        cached_keys,
        downloading_key,
        loading_key,
        progress,
        download_detail,
        error_key,
        HardwareSpecs::from_class(hw),
        lang,
    )
}

/// Split model cards into `(english_optimized, multilingual)`, ordering GPU models first and CPU
/// models second (with linked Quality-tier models first inside each hardware group).
///
/// Legacy unquantized `base` (290 MB) and `tiny` (150 MB) are superseded by `base-q5` (60 MB) and
/// `small-q5` (190 MB), so they are omitted from the Models grid unless already cached or active.
pub fn split_model_cards(cards: Vec<ModelCardItem>) -> (Vec<ModelCardItem>, Vec<ModelCardItem>) {
    let (mut en, mut ml): (Vec<_>, Vec<_>) = cards
        .into_iter()
        .filter(|c| {
            let legacy_cpu = matches!(c.key.as_str(), "base" | "tiny");
            !legacy_cpu || c.is_cached || c.is_selected || c.is_downloading
        })
        .partition(|c| c.is_english_only);
    en.sort_by_key(|c| (!c.is_gpu_model, c.quality_tier.is_empty()));
    ml.sort_by_key(|c| (!c.is_gpu_model, c.quality_tier.is_empty()));
    (en, ml)
}

/// Format a Unix epoch timestamp (seconds) as `YYYY-MM-DD HH:MM` in UTC.
pub fn format_timestamp_utc(ts_secs: f64) -> String {
    let secs = if ts_secs.is_finite() && ts_secs >= 0.0 {
        ts_secs.floor() as i64
    } else {
        0
    };
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year, m as u32, d as u32)
}

/// Convert `TranscriptEntry` items into Slint `HistoryRowItem` structs (local timezone timestamps).
pub fn build_history_rows(entries: &[TranscriptEntry]) -> Vec<HistoryRowItem> {
    build_history_rows_with_trash_meta(entries, 30, 0.0)
}

/// Convert active or trashed `TranscriptEntry` items into Slint `HistoryRowItem` structs.
pub fn build_history_rows_with_trash_meta(
    entries: &[TranscriptEntry],
    retention_days: i32,
    now_epoch_s: f64,
) -> Vec<HistoryRowItem> {
    entries
        .iter()
        .map(|e| {
            let mut meta_parts = Vec::new();
            if !e.model.is_empty() {
                meta_parts.push(e.model.as_str());
            }
            if !e.lang.is_empty() {
                meta_parts.push(e.lang.as_str());
            }
            let trash_expiry_text = match e.deleted_at {
                None => String::new(),
                Some(_) if retention_days <= 0 => "Kept until emptied".to_owned(),
                Some(del_ts) => {
                    let elapsed_days = ((now_epoch_s - del_ts).max(0.0) / 86_400.0).floor() as i32;
                    let left = (retention_days - elapsed_days).max(0);
                    if left <= 0 {
                        "Auto-deletes soon".to_owned()
                    } else if left == 1 {
                        "Auto-deletes in 1 day".to_owned()
                    } else {
                        format!("Auto-deletes in {left} days")
                    }
                }
            };
            HistoryRowItem {
                ts_key: format!("{:.6}", e.ts).into(),
                timestamp_text: format_timestamp_local(e.ts).into(),
                meta_text: meta_parts.join("  ·  ").into(),
                text: e.text.clone().into(),
                paste_failed: e.paste_failed,
                trash_expiry_text: trash_expiry_text.into(),
            }
        })
        .collect()
}

/// Filter transcript entries by search query (text or `YYYY-MM-DD HH:MM` stamp) and period index:
/// `0` = All time, `1` = Today, `2` = Yesterday, `3` = Last 7 days, `4` = Last 30 days.
pub fn filter_history_entries(
    entries: &[TranscriptEntry],
    query: &str,
    period_index: i32,
    now_epoch_s: f64,
) -> Vec<TranscriptEntry> {
    let q = query.trim().to_lowercase();
    let now_day = local_day_ordinal(now_epoch_s);

    entries
        .iter()
        .filter(|e| {
            let entry_day = local_day_ordinal(e.ts);
            let day_delta = now_day - entry_day;
            let period_ok = match period_index {
                1 => day_delta == 0,
                2 => day_delta == 1,
                3 => (0..=6).contains(&day_delta),
                4 => (0..=29).contains(&day_delta),
                _ => true,
            };
            if !period_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            e.text.to_lowercase().contains(&q)
                || format_timestamp_local(e.ts).to_lowercase().contains(&q)
                || format_timestamp_utc(e.ts).to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

/// Format a stored hotkey string (e.g. `"alt+q"`) into display form (`"Alt + Q"`).
pub fn format_hotkey_display(hotkey: &str) -> String {
    hotkey
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => "Ctrl".to_owned(),
            "alt" => "Alt".to_owned(),
            "shift" => "Shift".to_owned(),
            "win" | "super" | "meta" | "cmd" => "Win".to_owned(),
            "space" => "Space".to_owned(),
            "esc" | "escape" => "Esc".to_owned(),
            other => {
                let mut chars = other.chars();
                match chars.next() {
                    Some(first) => {
                        let mut out = first.to_uppercase().to_string();
                        out.push_str(chars.as_str());
                        out
                    }
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

/// Return the warning text when a non-English language is paired with an English-only model.
pub fn language_warning_text_for_specs(
    language: &str,
    model_size: &str,
    specs: HardwareSpecs,
) -> String {
    if language == "en" || !is_english_only_model(model_size) {
        return String::new();
    }
    let lang_name = supported_language_name(language).unwrap_or(language);
    let rec = recommend_model_for_specs(specs, language);
    let rec_label = model_short_name(rec);
    format!(
        "The current speech model only understands English. For {lang_name}, choose {rec_label} in Eqho → Models."
    )
}

/// Return the warning text when a non-English language is paired with an English-only model.
pub fn language_warning_text(language: &str, model_size: &str, hw: HardwareClass) -> String {
    language_warning_text_for_specs(language, model_size, HardwareSpecs::from_class(hw))
}

/// Status summary title for tray tooltip / window status.
pub fn status_summary_title(is_dictating: bool, hotkey: &str) -> String {
    let hk = format_hotkey_display(hotkey);
    if is_dictating {
        format!("Listening… (press {hk} to stop)")
    } else {
        format!("Ready — press {hk} to dictate")
    }
}

/// Parse `spoken => written` lines into a sorted replacement map.
pub fn parse_replacements_text(raw: &str) -> BTreeMap<String, String> {
    let mut rules = BTreeMap::new();
    for line in raw.lines() {
        if let Some((src, dst)) = line.split_once("=>") {
            let src = src.trim();
            let dst = dst.trim();
            if !src.is_empty() {
                rules.insert(src.to_owned(), dst.to_owned());
            }
        }
    }
    rules
}

/// Format replacement rules as `spoken => written` lines.
pub fn format_replacements_text(map: &BTreeMap<String, String>) -> String {
    map.iter()
        .map(|(k, v)| format!("{k} => {v}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parse `app.exe = typing` (or `= clipboard`) lines into a sorted paste-rules map.
pub fn parse_paste_rules_text(raw: &str) -> BTreeMap<String, String> {
    let mut rules = BTreeMap::new();
    for line in raw.lines() {
        if let Some((app, mode)) = line.split_once('=') {
            let app = app.trim().to_ascii_lowercase();
            let mode = mode.trim().to_ascii_lowercase();
            if !app.is_empty() && (mode == "typing" || mode == "clipboard") {
                rules.insert(app, mode);
            }
        }
    }
    rules
}

/// Format per-app paste rules as `app.exe = mode` lines.
pub fn format_paste_rules_text(map: &BTreeMap<String, String>) -> String {
    map.iter()
        .map(|(k, v)| format!("{k} = {v}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Display names for all 99 supported Whisper languages in tier order.
pub fn language_display_names() -> Vec<String> {
    LANGUAGE_TIERS
        .iter()
        .map(|e| e.name.to_owned())
        .collect()
}

/// Build Slint `LanguageOption` rows with crisp country flags for all 99 supported languages.
pub fn build_language_options() -> Vec<LanguageOption> {
    LANGUAGE_TIERS
        .iter()
        .map(|e| LanguageOption {
            code: e.code.into(),
            label: e.name.into(),
            flag: flag_image_for_language(e.code),
        })
        .collect()
}

/// Build onboarding Step 4 recommended model copy: `(summary, browser_viewable_url)`.
pub fn onboarding_model_copy(hw: HardwareClass, lang: &str) -> (String, String) {
    let rec_key = recommend_model_for_specs(HardwareSpecs::from_class(hw), lang);
    onboarding_model_copy_for_key(rec_key)
}

/// Build onboarding Step 4 summary + Hugging Face `blob/main/...` URL for a specific model key.
pub fn onboarding_model_copy_for_key(model_key: &str) -> (String, String) {
    let info = model_info(model_key);
    let size = info
        .map(|m| model_size_label(m.size_mb))
        .unwrap_or_default();
    let url = info.map(eqho_core::modelstore::ModelInfo::browse_url).unwrap_or_default();
    let summary = format!(
        "Selected: {} (~{size}). Downloads once and stays offline on this computer.",
        model_short_name(model_key)
    );
    (summary, url)
}

/// Build 4 curated light-to-heavy model choices for Onboarding Step 4 tailored to language & real PC specs.
pub fn build_onboarding_model_options_for_specs(
    specs: HardwareSpecs,
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
) -> Vec<OnboardingModelOption> {
    let recommended = recommend_model_for_specs(specs, lang);
    let picks: [(&str, &str); 4] = if lang == "en" {
        [
            ("base-q5", "Lightest & fastest — works on any CPU"),
            ("small.en-q5", "Fast & accurate on CPU, small footprint"),
            ("large-v3-turbo-q5", "Balanced — near-top accuracy, 3× lighter"),
            ("distil-large-v3", "Highest accuracy — best with a GPU"),
        ]
    } else {
        [
            ("base-q5", "Lightest & fastest multilingual — any CPU"),
            ("small-q5", "Fast multilingual on CPU, small footprint"),
            ("large-v3-turbo-q5", "Balanced — high accuracy, 3× lighter"),
            ("large-v3-turbo", "Highest multilingual accuracy — best with GPU"),
        ]
    };

    let active_key = if picks.iter().any(|(k, _)| *k == selected_key) {
        selected_key
    } else {
        recommended
    };

    picks
        .iter()
        .filter_map(|&(key, tagline)| {
            let info = model_info(key)?;
            Some(OnboardingModelOption {
                key: info.key.into(),
                name: model_short_name(info.key).into(),
                size_label: model_size_label(info.size_mb).into(),
                tagline: tagline.into(),
                browse_url: info.browse_url().into(),
                is_recommended: info.key == recommended,
                is_selected: info.key == active_key,
                is_cached: cached_keys.contains(&info.key),
            })
        })
        .collect()
}

/// Build 4 curated light-to-heavy model choices for Onboarding Step 4 tailored to language & hardware.
pub fn build_onboarding_model_options(
    hw: HardwareClass,
    lang: &str,
    selected_key: &str,
    cached_keys: &[&str],
) -> Vec<OnboardingModelOption> {
    build_onboarding_model_options_for_specs(
        HardwareSpecs::from_class(hw),
        lang,
        selected_key,
        cached_keys,
    )
}

/// Find the dropdown index for a language code (defaults to `0` = English).
pub fn language_index_for_code(code: &str) -> i32 {
    LANGUAGE_TIERS
        .iter()
        .position(|e| e.code == code)
        .unwrap_or(0) as i32
}

/// Resolve a language code from a dropdown index (defaults to `"en"`).
pub fn language_code_for_index(idx: i32) -> &'static str {
    LANGUAGE_TIERS
        .get(idx.max(0) as usize)
        .map(|e| e.code)
        .unwrap_or("en")
}

pub fn overlay_position_index(pos: &str) -> i32 {
    OVERLAY_POSITIONS
        .iter()
        .position(|&p| p == pos)
        .unwrap_or(0) as i32
}

pub fn overlay_position_key(idx: i32) -> &'static str {
    OVERLAY_POSITIONS
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or("bottom-center")
}

pub fn overlay_monitor_index(monitor: &str) -> i32 {
    OVERLAY_MONITORS
        .iter()
        .position(|&m| m == monitor)
        .unwrap_or(0) as i32
}

pub fn overlay_monitor_key(idx: i32) -> &'static str {
    OVERLAY_MONITORS
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or("active")
}

pub fn overlay_font_family_index(family: &str) -> i32 {
    let norm = normalize_overlay_font_family(family);
    OVERLAY_FONT_FAMILIES
        .iter()
        .position(|&f| f == norm)
        .unwrap_or(0) as i32
}

pub fn overlay_font_family_key(idx: i32) -> &'static str {
    OVERLAY_FONT_FAMILIES
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or("segoe")
}

pub fn overlay_font_style_index(style: &str) -> i32 {
    let norm = normalize_overlay_font_style(style);
    OVERLAY_FONT_STYLES
        .iter()
        .position(|&s| s == norm)
        .unwrap_or(0) as i32
}

pub fn overlay_font_style_key(idx: i32) -> &'static str {
    OVERLAY_FONT_STYLES
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or("regular")
}

/// Map `Settings::overlay_subtitle_style` to the 3-segment UI tab index (`0` = Outline,
/// `1` = Caption Box, `2` = Drop Shadow) or `-1` when Subtitle Style is inactive (`"none"`).
#[must_use]
pub fn overlay_subtitle_style_index(style: &str) -> i32 {
    match normalize_overlay_subtitle_style(style) {
        "outline" => 0,
        "box" => 1,
        "shadow" => 2,
        _ => -1,
    }
}

/// Map the 3-segment Subtitle Style tab index back to a `Settings::overlay_subtitle_style` key.
#[must_use]
pub fn overlay_subtitle_style_key(idx: i32) -> &'static str {
    match idx {
        0 => "outline",
        1 => "box",
        2 => "shadow",
        _ => "none",
    }
}

fn overlay_visual_matches(settings: &Settings, preset: &OverlayPreset) -> bool {
    let s_sub = normalize_overlay_subtitle_style(&settings.overlay_subtitle_style);
    let p_sub = normalize_overlay_subtitle_style(&preset.overlay_subtitle_style);
    let subtitle_ok = if p_sub == "none" {
        s_sub == "none"
    } else {
        s_sub != "none"
    };
    (settings.overlay_pill_scale - preset.overlay_pill_scale).abs() < 0.005
        && (settings.overlay_opacity - preset.overlay_opacity).abs() < 0.005
        && (settings.overlay_panel_opacity - preset.overlay_panel_opacity).abs() < 0.005
        && settings.overlay_panel_blur == preset.overlay_panel_blur
        && settings.overlay_font_size == preset.overlay_font_size
        && normalize_overlay_font_family(&settings.overlay_font_family)
            == normalize_overlay_font_family(&preset.overlay_font_family)
        && normalize_overlay_font_style(&settings.overlay_font_style)
            == normalize_overlay_font_style(&preset.overlay_font_style)
        && subtitle_ok
}

/// Detect which overlay preset (`"default"`, `"glass"`, `"subtitles"`, `"compact"`, `"custom"`,
/// or `""` when manually customized) matches the current visual overlay settings.
#[must_use]
pub fn detect_active_overlay_preset(settings: &Settings) -> &'static str {
    for key in ["default", "glass", "subtitles", "compact"] {
        if let Some(preset) = OverlayPreset::builtin(key)
            && overlay_visual_matches(settings, &preset)
        {
            return key;
        }
    }
    if let Some(custom) = settings.overlay_custom_preset.as_ref()
        && overlay_visual_matches(settings, custom)
    {
        return "custom";
    }
    ""
}

/// Sync all Overlay Settings modal controls on `DashboardWindow` from `Settings`.
pub fn sync_overlay_settings_to_window(window: &DashboardWindow, settings: &Settings) {
    window.set_overlay_enabled(settings.overlay_enabled);
    window.set_overlay_show_text(settings.overlay_show_text);
    window.set_overlay_show_level(settings.overlay_show_level);
    window.set_overlay_controls_enabled(settings.overlay_controls_enabled);
    window.set_overlay_controls_pinned(settings.overlay_controls_pinned);
    window.set_overlay_monitor_index(overlay_monitor_index(&settings.overlay_monitor));
    window.set_overlay_position_index(overlay_position_index(&settings.overlay_position));
    window.set_overlay_pill_scale_pct((settings.overlay_pill_scale * 100.0).round() as i32);
    window.set_overlay_see_through_pct(((1.0 - settings.overlay_opacity) * 100.0).round() as i32);
    window.set_overlay_panel_see_through_pct(
        ((1.0 - settings.overlay_panel_opacity) * 100.0).round() as i32,
    );
    window.set_overlay_panel_blur_pct(settings.overlay_panel_blur.clamp(0, 100));
    window.set_overlay_font_size(settings.overlay_font_size);
    window.set_overlay_font_family_index(overlay_font_family_index(&settings.overlay_font_family));
    window.set_overlay_font_style_index(overlay_font_style_index(&settings.overlay_font_style));
    window.set_overlay_subtitle_style_index(overlay_subtitle_style_index(
        &settings.overlay_subtitle_style,
    ));
    window.set_overlay_has_custom_preset(settings.overlay_custom_preset.is_some());
    window.set_overlay_active_preset(detect_active_overlay_preset(settings).into());
}

pub fn volume_duck_index(opt: &str) -> i32 {
    VOLUME_DUCK_OPTIONS
        .iter()
        .position(|(k, _)| *k == opt)
        .unwrap_or(0) as i32
}

pub fn volume_duck_key(idx: i32) -> &'static str {
    VOLUME_DUCK_OPTIONS
        .get(idx.max(0) as usize)
        .map(|(k, _)| *k)
        .unwrap_or("off")
}

pub fn theme_mode_index(theme: &str) -> i32 {
    THEME_MODES
        .iter()
        .position(|&t| t == theme)
        .unwrap_or(1) as i32
}

pub fn theme_mode_key(idx: i32) -> &'static str {
    THEME_MODES
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or("dark")
}

pub fn ui_scale_index(scale: f64) -> i32 {
    UI_SCALE_LEVELS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (*a - scale)
                .abs()
                .partial_cmp(&(*b - scale).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i as i32)
        .unwrap_or(1)
}

pub fn ui_scale_value(idx: i32) -> f64 {
    UI_SCALE_LEVELS
        .get(idx.max(0) as usize)
        .copied()
        .unwrap_or(1.25)
}

/// Convert `Settings::ui_scale` (`1.0..=2.0`, default `1.25`) into a balanced `Theme.scale`
/// multiplier relative to the `125%` baseline (`100% -> 0.88`, `125% -> 1.00`, `150% -> 1.12`,
/// `175% -> 1.24`, `200% -> 1.38`) so every control stays crisp and proportional across zooms.
#[must_use]
pub fn ui_zoom_factor(scale: f64) -> f32 {
    if !scale.is_finite() {
        return 1.0;
    }
    match ui_scale_index(scale) {
        0 => 0.88,
        1 => 1.00,
        2 => 1.12,
        3 => 1.24,
        _ => 1.38,
    }
}

/// Recommended logical `(width, height)` for the dashboard window at a given `Settings::ui_scale`.
#[must_use]
pub fn ui_window_size_for_scale(scale: f64) -> (f32, f32) {
    let factor = ui_zoom_factor(scale);
    let w = (940.0 * factor).clamp(800.0, 1340.0).round();
    let h = (560.0 * factor).clamp(500.0, 820.0).round();
    (w, h)
}

/// Map `Settings::engine_backend` to the Models tab `TabList` index (`0` = Auto, `1` = GPU/Vulkan, `2` = CPU).
pub fn engine_backend_index(backend: &str) -> i32 {
    match backend.trim().to_ascii_lowercase().as_str() {
        "vulkan" | "gpu" => 1,
        "cpu" => 2,
        _ => 0,
    }
}

/// Map the Models tab `TabList` index back to a stored `Settings::engine_backend` string.
pub fn engine_backend_key(idx: i32) -> &'static str {
    match idx {
        1 => "vulkan",
        2 => "cpu",
        _ => "auto",
    }
}

/// Map `Settings::delivery_mode` to the General tab `TabList` index (`0` = Batch, `1` = Live).
#[must_use]
pub fn delivery_mode_index(mode: &str) -> i32 {
    if mode.trim().eq_ignore_ascii_case("live") {
        1
    } else {
        0
    }
}

/// Map the General tab `TabList` index back to a stored `Settings::delivery_mode` string.
#[must_use]
pub fn delivery_mode_key(idx: i32) -> &'static str {
    if idx == 1 { "live" } else { "batch" }
}

/// Map `Settings::history_trash_days` to the Settings dropdown index.
#[must_use]
pub fn history_trash_days_index(days: i32) -> i32 {
    HISTORY_TRASH_OPTIONS
        .iter()
        .position(|(_, d)| *d == days)
        .unwrap_or(2) as i32
}

/// Map the Settings trash-retention dropdown index back to days (`0` = Never).
#[must_use]
pub fn history_trash_days_value(idx: i32) -> i32 {
    HISTORY_TRASH_OPTIONS
        .get(idx.max(0) as usize)
        .map(|(_, d)| *d)
        .unwrap_or(30)
}

fn gpu_driver_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Metal"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "Vulkan"
    }
}

/// Clear human-readable description of the currently active speech engine & hardware backend.
#[must_use]
pub fn format_active_engine_display(
    engine_backend: &str,
    hw: HardwareClass,
    gpu_name: Option<&str>,
    cpu_threads: u32,
) -> String {
    let pref = engine_backend.trim().to_ascii_lowercase();
    let using_gpu = match pref.as_str() {
        "cpu" => false,
        "vulkan" | "gpu" | "metal" => true,
        _ => hw == HardwareClass::Gpu,
    };
    let drv = gpu_driver_label();
    if using_gpu {
        if let Some(name) = gpu_name.filter(|n| !n.trim().is_empty()) {
            format!("GPU ({drv} — {}) · whisper.cpp 1.8.4", name.trim())
        } else {
            format!("GPU ({drv}) · whisper.cpp 1.8.4")
        }
    } else {
        format!("CPU ({cpu_threads} threads) · whisper.cpp 1.8.4")
    }
}

/// Concise hardware driver / backend line for `Settings -> About -> Driver`.
#[must_use]
pub fn format_active_driver_display(
    engine_backend: &str,
    hw: HardwareClass,
    gpu_name: Option<&str>,
    cpu_threads: u32,
) -> String {
    let pref = engine_backend.trim().to_ascii_lowercase();
    let using_gpu = match pref.as_str() {
        "cpu" => false,
        "vulkan" | "gpu" | "metal" => true,
        _ => hw == HardwareClass::Gpu,
    };
    let drv = gpu_driver_label();
    if using_gpu {
        if let Some(name) = gpu_name.filter(|n| !n.trim().is_empty()) {
            format!("{drv} · {}", name.trim())
        } else {
            drv.to_owned()
        }
    } else {
        format!("CPU · {cpu_threads} threads")
    }
}

/// Dynamic window title showing the active model (and live listening indicator when dictating).
pub fn dashboard_window_title(model_key: &str, is_dictating: bool) -> String {
    let model = model_short_name(model_key);
    if is_dictating {
        format!("Eqho — {model} · Listening…")
    } else {
        format!("Eqho — {model}")
    }
}

/// Push `Settings` and real probed PC specs onto a live `DashboardWindow`.
pub fn apply_settings_to_window_with_specs(
    window: &DashboardWindow,
    settings: &Settings,
    specs: HardwareSpecs,
    gpu_name: Option<&str>,
    is_dark: bool,
) {
    window.global::<Theme>().set_dark(is_dark);
    window.set_window_title(dashboard_window_title(&settings.model_size, false).into());

    window.set_language_options(ModelRc::new(VecModel::from(build_language_options())));
    window.set_language_index(language_index_for_code(&settings.language));
    window.set_language_warning(
        language_warning_text_for_specs(&settings.language, &settings.model_size, specs).into(),
    );

    window.set_vad_sensitivity_pct((settings.vad_sensitivity * 100.0).round() as i32);
    window.set_hotkey_display(format_hotkey_display(&settings.hotkey).into());
    window.set_hotkey_mode_index(if settings.hotkey_mode == "hold" { 1 } else { 0 });
    window.set_initial_prompt(settings.initial_prompt.clone().into());
    window.set_format_cleanup(settings.format_cleanup);
    window.set_sound_feedback(settings.sound_feedback);
    window.set_history_enabled(settings.history_enabled);
    window.set_delivery_mode_index(delivery_mode_index(&settings.delivery_mode));
    window.set_paste_mode_index(if settings.auto_paste { 0 } else { 1 });

    window.set_hardware_summary(hardware_summary_for_specs(specs, gpu_name).into());
    window.set_engine_backend_index(engine_backend_index(&settings.engine_backend));
    window.set_model_dir_display(settings.resolve_model_dir().display().to_string().into());

    window.set_theme_mode_index(theme_mode_index(&settings.theme));
    window.set_ui_scale_index(ui_scale_index(settings.ui_scale));
    window.global::<Theme>().set_scale(ui_zoom_factor(settings.ui_scale));
    window.set_history_trash_days_index(history_trash_days_index(settings.history_trash_days));
    window.set_remove_fillers(settings.remove_fillers);
    window.set_voice_commands(settings.voice_commands);
    window.set_replacements_text(format_replacements_text(&settings.replacements).into());
    window.set_paste_rules_text(format_paste_rules_text(&settings.paste_rules).into());
    window.set_volume_duck_index(volume_duck_index(&settings.volume_duck));
    window.set_start_with_windows(settings.start_with_windows);
    #[cfg(windows)]
    window.set_autostart_label("Start with Windows".into());
    #[cfg(not(windows))]
    window.set_autostart_label("Start at login".into());
    window.set_analytics_enabled(settings.analytics_enabled);

    sync_overlay_settings_to_window(window, settings);

    window.set_onboarding_active(!settings.onboarding_done);
    window.set_onboarding_duck_mute(settings.volume_duck == "mute");
    let rec_key = recommend_model_for_specs(specs, &settings.language);
    let selected_key = if settings.onboarding_done {
        settings.model_size.as_str()
    } else {
        rec_key
    };
    let (model_summary, model_url) = onboarding_model_copy_for_key(selected_key);
    window.set_onboarding_selected_model(selected_key.into());
    window.set_onboarding_selected_model_name(model_short_name(selected_key).into());
    window.set_onboarding_model_summary(model_summary.into());
    window.set_onboarding_model_url(model_url.into());
    window.set_onboarding_model_options(ModelRc::new(VecModel::from(
        build_onboarding_model_options_for_specs(specs, &settings.language, selected_key, &[]),
    )));
    let hk = format_hotkey_display(&settings.hotkey);
    let how = if settings.hotkey_mode == "hold" {
        format!("Hold {hk} down, say a sentence, then let go.")
    } else {
        format!("Press {hk}, say a sentence, press {hk} again.")
    };
    window.set_onboarding_try_hint(
        format!("{how} Your words appear where your cursor is. Try it here:").into(),
    );
}

/// Push `Settings` and hardware metadata onto a live `DashboardWindow`.
pub fn apply_settings_to_window(
    window: &DashboardWindow,
    settings: &Settings,
    hw: HardwareClass,
    is_dark: bool,
) {
    apply_settings_to_window_with_specs(
        window,
        settings,
        HardwareSpecs::from_class(hw),
        None,
        is_dark,
    );
    window.set_hardware_summary(hardware_summary_text(hw).into());
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn delivery_mode_index_and_key_normalize_case_and_fallback() {
        assert_eq!(delivery_mode_index("batch"), 0);
        assert_eq!(delivery_mode_index("BATCH"), 0);
        assert_eq!(delivery_mode_index("live"), 1);
        assert_eq!(delivery_mode_index("LIVE"), 1);
        assert_eq!(delivery_mode_index("  LiVe  "), 1);
        assert_eq!(delivery_mode_index(""), 0);
        assert_eq!(delivery_mode_index("unknown"), 0);

        assert_eq!(delivery_mode_key(0), "batch");
        assert_eq!(delivery_mode_key(1), "live");
        assert_eq!(delivery_mode_key(-1), "batch");
        assert_eq!(delivery_mode_key(2), "batch");
    }

    #[test]
    fn model_card_recommended_badge_tracks_real_pc_specs_globally() {
        let cases: [(HardwareSpecs, &str, Option<&str>, &str, &str); 5] = [
            (
                HardwareSpecs {
                    gpu_vram_mb: 12 * 1024,
                    cpu_threads: 12,
                    cpu_fast_simd: true,
                    available_ram_mb: Some(16 * 1024),
                },
                "en",
                Some("distil-large-v3"),
                "large-v3-turbo",
                "distil-large-v3",
            ),
            // 6 GB RTX 3060 Laptop reports ~5968 MiB dedicated VRAM and must still get GpuHigh recs.
            (
                HardwareSpecs {
                    gpu_vram_mb: 5968,
                    cpu_threads: 16,
                    cpu_fast_simd: true,
                    available_ram_mb: Some(16 * 1024),
                },
                "en",
                Some("distil-large-v3"),
                "large-v3-turbo",
                "distil-large-v3",
            ),
            (
                HardwareSpecs {
                    gpu_vram_mb: 4 * 1024,
                    cpu_threads: 8,
                    cpu_fast_simd: true,
                    available_ram_mb: Some(8 * 1024),
                },
                "en",
                Some("distil-medium.en"),
                "large-v3-turbo-q5",
                "large-v3-turbo-q5",
            ),
            (
                HardwareSpecs {
                    gpu_vram_mb: 0,
                    cpu_threads: 8,
                    cpu_fast_simd: true,
                    available_ram_mb: Some(16 * 1024),
                },
                "en",
                Some("small.en-q5"),
                "small-q5",
                "small.en-q5",
            ),
            (
                HardwareSpecs {
                    gpu_vram_mb: 0,
                    cpu_threads: 2,
                    cpu_fast_simd: false,
                    available_ram_mb: Some(3072),
                },
                "en",
                None,
                "base-q5",
                "base-q5",
            ),
        ];

        for (specs, lang, expected_en, expected_ml, expected_onb) in cases {
            let cards = build_model_cards_for_specs(
                "small.en-q5",
                &[],
                None,
                None,
                0.0,
                "",
                None,
                specs,
                lang,
            );
            let (en_cards, ml_cards) = split_model_cards(cards);
            let rec_en: Vec<_> = en_cards
                .iter()
                .filter(|c| !c.recommendation.is_empty())
                .map(|c| c.key.as_str())
                .collect();
            let rec_ml: Vec<_> = ml_cards
                .iter()
                .filter(|c| !c.recommendation.is_empty())
                .map(|c| c.key.as_str())
                .collect();
            assert_eq!(rec_en.first().copied(), expected_en);
            assert_eq!(rec_en.len(), usize::from(expected_en.is_some()));
            assert_eq!(rec_ml, vec![expected_ml]);

            let onboarding = build_onboarding_model_options_for_specs(specs, lang, "", &[]);
            let rec_onb: Vec<_> = onboarding.iter().filter(|o| o.is_recommended).collect();
            assert_eq!(rec_onb.len(), 1);
            assert_eq!(rec_onb[0].key.as_str(), expected_onb);
        }

        let summary = hardware_summary_for_specs(
            HardwareSpecs {
                gpu_vram_mb: 0,
                cpu_threads: 8,
                cpu_fast_simd: true,
                available_ram_mb: Some(23 * 1024),
            },
            None,
        );
        assert!(summary.contains("8 CPU threads"));
        assert!(summary.contains("23 GB RAM"));
    }

    #[test]
    fn detect_active_overlay_preset_tracks_builtins_custom_and_tweaked() {
        let mut s = Settings::default();
        assert_eq!(detect_active_overlay_preset(&s), "default");

        assert!(s.apply_builtin_overlay_preset("glass"));
        assert_eq!(detect_active_overlay_preset(&s), "glass");

        assert!(s.apply_builtin_overlay_preset("subtitles"));
        assert_eq!(detect_active_overlay_preset(&s), "subtitles");
        assert_eq!(overlay_subtitle_style_index(&s.overlay_subtitle_style), 0);

        // Switching subtitle readability styles keeps Subtitles preset highlighted.
        s.overlay_subtitle_style = "box".to_owned();
        assert_eq!(detect_active_overlay_preset(&s), "subtitles");
        assert_eq!(overlay_subtitle_style_index(&s.overlay_subtitle_style), 1);

        s.overlay_subtitle_style = "shadow".to_owned();
        assert_eq!(detect_active_overlay_preset(&s), "subtitles");
        assert_eq!(overlay_subtitle_style_index(&s.overlay_subtitle_style), 2);

        assert!(s.apply_builtin_overlay_preset("compact"));
        assert_eq!(detect_active_overlay_preset(&s), "compact");
        assert_eq!(overlay_subtitle_style_index(&s.overlay_subtitle_style), -1);

        s.overlay_font_size = 21;
        assert_eq!(detect_active_overlay_preset(&s), "");

        s.save_custom_overlay_preset();
        assert_eq!(detect_active_overlay_preset(&s), "custom");
    }

    #[test]
    fn quality_picker_maps_english_and_multilingual_tiers_and_download_state() {
        let gpu_high = HardwareSpecs {
            gpu_vram_mb: 12 * 1024,
            cpu_threads: 12,
            cpu_fast_simd: true,
            available_ram_mb: Some(32 * 1024),
        };
        let cpu_only = HardwareSpecs {
            gpu_vram_mb: 0,
            cpu_threads: 8,
            cpu_fast_simd: true,
            available_ram_mb: Some(16 * 1024),
        };
        assert_eq!(quality_tier_model_key("en", 0), "small.en-q5");
        assert_eq!(quality_tier_model_key("en", 3), "distil-large-v3");
        // Multilingual GPU maps all 4 GPU models cleanly: Fast -> Turbo Q5, Balanced -> Medium, High -> Turbo, Best -> Large v3
        assert_eq!(quality_tier_model_key_for_hardware("bg", 0, true), "large-v3-turbo-q5");
        assert_eq!(quality_tier_model_key_for_hardware("bg", 1, true), "medium");
        assert_eq!(quality_tier_model_key_for_hardware("bg", 2, true), "large-v3-turbo");
        assert_eq!(quality_tier_model_key_for_hardware("bg", 3, true), "large-v3");
        // Multilingual CPU maps 3 CPU models cleanly: Fast -> Base Q5, Balanced -> Small Q5, High -> Small
        assert_eq!(quality_tier_model_key_for_hardware("bg", 0, false), "base-q5");
        assert_eq!(quality_tier_model_key_for_hardware("bg", 1, false), "small-q5");
        assert_eq!(quality_tier_model_key_for_hardware("bg", 2, false), "small");
        assert_eq!(model_quality_tier("distil-large-v3"), "Best");
        assert_eq!(model_quality_tier("large-v3-turbo"), "High");
        assert_eq!(model_quality_tier_for_hardware("small-q5", false), "Balanced");
        assert_eq!(model_quality_tier("tiny"), "");

        let en_state = build_quality_picker_state(
            "en",
            "distil-large-v3",
            &["distil-large-v3", "small.en-q5"],
            None,
            None,
            0.0,
            "",
            None,
            gpu_high,
        );
        assert_eq!(en_state.current_index, 3);
        assert!(!en_state.is_downloading);
        assert_eq!(en_state.options[3].label.as_str(), "Best");
        assert!(en_state.options[3].is_recommended);
        assert!(en_state.options[3].is_cached);
        assert!(!en_state.options[3].is_downloading);
        assert!(en_state.options[0].is_cached);
        assert!(!en_state.options[2].is_cached);
        assert_eq!(en_state.detail_text, "Using Distil Large v3");

        // Multilingual on CPU exposes 3 CPU tiers cleanly.
        let cpu_multi = build_quality_picker_state_for_engine(
            "es",
            "small-q5",
            &["small-q5"],
            None,
            None,
            0.0,
            "",
            None,
            cpu_only,
            "auto",
        );
        assert_eq!(cpu_multi.options.len(), 3);
        assert_eq!(cpu_multi.current_index, 1);
        assert!(cpu_multi.options[1].is_recommended);

        // Active download highlights the tier being downloaded and sets `is_downloading` on that option.
        let dl_state = build_quality_picker_state(
            "es",
            "large-v3-turbo",
            &["large-v3-turbo"],
            Some("large-v3-turbo-q5"),
            None,
            0.45,
            "Downloading 45%",
            None,
            gpu_high,
        );
        assert_eq!(dl_state.current_index, 0);
        assert!(dl_state.is_downloading);
        assert!(dl_state.options[0].is_downloading);
        assert!(!dl_state.options[2].is_downloading);
        assert!((dl_state.download_progress - 0.45).abs() < 1e-6);
        assert!(dl_state.detail_text.contains("Downloading 45%"));
    }
}
