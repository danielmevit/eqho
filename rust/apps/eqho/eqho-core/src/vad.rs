//! Adaptive VAD, bounded phrase segmenter, block assembler, voice features,
//! waveform downsampling, and hallucination gating.

use std::collections::VecDeque;
use std::f32::consts::PI;

pub const SAMPLE_RATE: usize = 16_000;
pub const CHUNK_DURATION_S: f64 = 0.5;
pub const CHUNK_SAMPLES: usize = 8_000;
/// Finer 250 ms audio chunk size used by the coordinator so Live delivery reacts rapidly to
/// short natural pauses without waiting for multiple 500 ms chunks.
pub const FINE_CHUNK_SAMPLES: usize = 4_000;
pub const WAVE_BLOCK_SAMPLES: usize = 800;
pub const WAVE_POINTS: usize = 48;

pub const SILENCE_THRESHOLD: f32 = 0.003;
pub const VAD_THRESHOLD_MIN: f32 = 0.0009;
pub const VAD_NOISE_MULTIPLIER: f32 = 3.5;
pub const SILENCE_TIMEOUT_S: f64 = 1.2;
/// Shorter pause commit threshold used when Live delivery mode is active (~0.45 s).
pub const LIVE_SILENCE_TIMEOUT_S: f64 = 0.45;
/// Soft pause commit threshold in Live mode after continuous speech exceeds this duration.
pub const LIVE_SOFT_FLUSH_S: f64 = 3.5;
/// Maximum continuous speech duration before forcing a Live delivery flush.
pub const LIVE_MAX_PHRASE_S: f64 = 6.0;
pub const MIN_PHRASE_DURATION_S: f64 = 0.4;
pub const PARTIAL_INTERVAL_S: f64 = 1.0;
pub const LIVE_PARTIAL_INTERVAL_S: f64 = 0.75;
pub const PARTIAL_TAIL_SECONDS: f64 = 10.0;
pub const PARTIAL_MAX_INFER_S: f64 = 1.5;

pub const NEAR_SILENCE_FACTOR: f32 = 1.5;
pub const NO_SPEECH_PROB_MAX: f32 = 0.6;
/// Unconditional no-speech ceiling: when Whisper itself is >80% certain a segment contains no
/// speech, drop it even if its token logprob is high (typical of YouTube outro hallucinations).
pub const NO_SPEECH_PROB_HARD_MAX: f32 = 0.80;
pub const AVG_LOGPROB_MIN: f32 = -1.0;

pub const HALLUCINATION_BLOCKLIST: &[&str] = &[
    "thank you",
    "thank you very much",
    "thank you so much",
    "thanks",
    "thanks for watching",
    "thank you for watching",
    "thanks for listening",
    "thank you for listening",
    "see you soon",
    "see you next time",
    "see you later",
    "see you in the next video",
    "please subscribe",
    "like and subscribe",
    "subscribe",
    "you",
    "bye",
    "bye-bye",
    "bye bye",
    "goodbye",
    "the end",
    "so",
    "subtitles by the amara.org community",
    "благодаря",
    "благодарам",
    "благодаря за гледането",
    "благодаря ви за вниманието",
    "спасибо",
    "спасибо за просмотр",
    "дякую",
    "дякую за перегляд",
    "субтитрувальниця оля шор",
    "оля шор",
    "продолжение следует",
    "[blank_audio]",
    "[music]",
    "(music)",
    "1",
    "2",
];

/// Phrases that are overwhelmingly YouTube-outro Whisper silence hallucinations when emitted on
/// low-speech-probability segments (even inside longer multi-segment clips).
const OUTRO_HALLUCINATIONS: &[&str] = &[
    "thank you",
    "thank you very much",
    "thank you so much",
    "thanks for watching",
    "thank you for watching",
    "thanks for listening",
    "thank you for listening",
    "see you soon",
    "see you next time",
    "see you in the next video",
    "please subscribe",
    "like and subscribe",
    "bye-bye",
    "bye bye",
    "the end",
    "subtitles by the amara.org community",
    "благодаря",
    "благодаря за гледането",
    "благодаря ви за вниманието",
    "спасибо за просмотр",
    "дякую за перегляд",
    "субтитрувальниця оля шор",
    "продолжение следует",
    "[blank_audio]",
    "[music]",
    "(music)",
];

/// Notorious Whisper training-data subtitle-credit artifacts (especially in Slavic & multilingual
/// models) that NEVER appear in normal dictation and should always be stripped from segments.
const SUBTITLE_CREDIT_SUBSTRINGS: &[&str] = &[
    "субтитрувальниця оля шор",
    "оля шор субтитрувальниця",
    "субтитрувальниця",
    "оля шор",
    "субтитры создавал",
    "субтитры сделал",
    "редактор субтитров",
    "subtitles by the amara.org community",
    "amara.org",
];

const FFT_N: usize = 1024;

/// Reassembles small mic blocks (e.g. 50 ms / 800 samples) into exact
/// `chunk_samples` (default 8000 / 0.5 s) chunks without losing residual samples.
#[derive(Debug, Clone)]
pub struct BlockAssembler {
    chunk_samples: usize,
    buf: Vec<f32>,
}

impl Default for BlockAssembler {
    fn default() -> Self {
        Self::new(CHUNK_SAMPLES)
    }
}

impl BlockAssembler {
    pub fn new(chunk_samples: usize) -> Self {
        let cap = chunk_samples.max(1);
        Self {
            chunk_samples: cap,
            buf: Vec::with_capacity(cap * 2),
        }
    }

    pub fn push(&mut self, block: &[f32]) -> Vec<Vec<f32>> {
        self.buf.extend_from_slice(block);
        let mut chunks = Vec::new();
        while self.buf.len() >= self.chunk_samples {
            let chunk: Vec<f32> = self.buf.drain(..self.chunk_samples).collect();
            chunks.push(chunk);
        }
        chunks
    }

    pub fn flush(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.buf)
    }

    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }
}

/// Adaptive energy-based VAD threshold tracker.
#[derive(Debug, Clone)]
pub struct AdaptiveVad {
    noise_floor: Option<f32>,
    sensitivity: f32,
    threshold: f32,
}

impl Default for AdaptiveVad {
    fn default() -> Self {
        Self::new(1.0)
    }
}

impl AdaptiveVad {
    pub fn new(sensitivity: f32) -> Self {
        let sens = sanitize_sensitivity(sensitivity);
        Self {
            noise_floor: None,
            sensitivity: sens,
            threshold: SILENCE_THRESHOLD / sens,
        }
    }

    pub fn set_sensitivity(&mut self, sensitivity: f32) {
        self.sensitivity = sanitize_sensitivity(sensitivity);
    }

    pub fn sensitivity(&self) -> f32 {
        self.sensitivity
    }

    pub fn noise_floor(&self) -> Option<f32> {
        self.noise_floor
    }

    pub fn threshold(&self) -> f32 {
        self.threshold
    }

    pub fn update(&mut self, rms: f32) -> f32 {
        let rms = if rms.is_finite() { rms.max(0.0) } else { 0.0 };
        let nf = match self.noise_floor {
            None => rms,
            Some(prev) if rms < prev => rms,
            Some(prev) => prev + (rms - prev) * 0.02,
        };
        self.noise_floor = Some(nf);
        let raw_gate = (nf * VAD_NOISE_MULTIPLIER).clamp(VAD_THRESHOLD_MIN, SILENCE_THRESHOLD);
        self.threshold = raw_gate / self.sensitivity;
        self.threshold
    }
}

fn sanitize_sensitivity(sensitivity: f32) -> f32 {
    if sensitivity.is_finite() {
        sensitivity.clamp(0.5, 2.0)
    } else {
        1.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum VadEvent {
    PartialReady(Vec<f32>),
    PhraseReady {
        audio: Vec<f32>,
        peak_rms: f32,
        threshold: f32,
    },
}

/// Bounded speech/silence phrase segmenter with pre-roll ring buffer and max
/// phrase duration cap.
#[derive(Debug, Clone)]
pub struct PhraseSegmenter {
    vad: AdaptiveVad,
    max_preroll_chunks: usize,
    max_phrase_samples: usize,
    live_mode: bool,
    preroll: VecDeque<Vec<f32>>,
    chunks: Vec<Vec<f32>>,
    total_samples: usize,
    utterance_peak: f32,
    is_speaking: bool,
    speech_s: f64,
    silence_s: f64,
    since_partial_s: f64,
}

impl Default for PhraseSegmenter {
    fn default() -> Self {
        Self::new(1.0, 2, 30.0)
    }
}

impl PhraseSegmenter {
    pub fn new(sensitivity: f32, max_preroll_chunks: usize, max_phrase_s: f64) -> Self {
        let max_phrase_samples = ((max_phrase_s.max(1.0)) * SAMPLE_RATE as f64).round() as usize;
        Self {
            vad: AdaptiveVad::new(sensitivity),
            max_preroll_chunks,
            max_phrase_samples,
            live_mode: false,
            preroll: VecDeque::with_capacity(max_preroll_chunks + 1),
            chunks: Vec::new(),
            total_samples: 0,
            utterance_peak: 0.0,
            is_speaking: false,
            speech_s: 0.0,
            silence_s: 0.0,
            since_partial_s: 0.0,
        }
    }

    /// Enable or disable snappy Live delivery segmentation (shorter pause timeout & continuous
    /// flush cap so dictated words stream into the target app without multi-second lag).
    pub fn set_live_mode(&mut self, live: bool) {
        self.live_mode = live;
    }

    pub fn is_live_mode(&self) -> bool {
        self.live_mode
    }

    pub fn set_sensitivity(&mut self, sensitivity: f32) {
        self.vad.set_sensitivity(sensitivity);
    }

    pub fn noise_floor(&self) -> Option<f32> {
        self.vad.noise_floor()
    }

    pub fn threshold(&self) -> f32 {
        self.vad.threshold()
    }

    pub fn is_speaking(&self) -> bool {
        self.is_speaking
    }

    pub fn buffered_samples(&self) -> usize {
        if self.is_speaking {
            self.total_samples
        } else {
            self.preroll.iter().map(Vec::len).sum()
        }
    }

    pub fn push_chunk(&mut self, chunk: &[f32]) -> Vec<VadEvent> {
        let mut events = Vec::new();
        if chunk.is_empty() {
            return events;
        }

        let rms = chunk_rms(chunk);
        let threshold = self.vad.update(rms);
        let chunk_dur = chunk.len() as f64 / SAMPLE_RATE as f64;

        if rms > threshold {
            self.silence_s = 0.0;
            if !self.is_speaking {
                self.is_speaking = true;
                self.speech_s = 0.0;
                self.since_partial_s = 0.0;
                while let Some(pre) = self.preroll.pop_front() {
                    let pre_rms = chunk_rms(&pre);
                    self.utterance_peak = self.utterance_peak.max(pre_rms);
                    self.total_samples += pre.len();
                    self.chunks.push(pre);
                }
            }

            self.chunks.push(chunk.to_vec());
            self.total_samples += chunk.len();
            self.utterance_peak = self.utterance_peak.max(rms);
            self.speech_s += chunk_dur;
            self.since_partial_s += chunk_dur;

            let effective_max_samples = if self.live_mode {
                self.max_phrase_samples
                    .min((LIVE_MAX_PHRASE_S * SAMPLE_RATE as f64).round() as usize)
            } else {
                self.max_phrase_samples
            };
            let buf_duration = self.total_samples as f64 / SAMPLE_RATE as f64;
            let live_soft_dip = self.live_mode
                && buf_duration >= LIVE_SOFT_FLUSH_S
                && rms < threshold * 1.45;
            if self.total_samples >= effective_max_samples || live_soft_dip {
                if let Some(ev) = self.emit_phrase(threshold) {
                    events.push(ev);
                }
                return events;
            }

            let partial_interval = if self.live_mode {
                LIVE_PARTIAL_INTERVAL_S
            } else {
                PARTIAL_INTERVAL_S
            };
            if self.speech_s > 1.0 && self.since_partial_s >= partial_interval {
                self.since_partial_s = 0.0;
                let tail_chunks = ((PARTIAL_TAIL_SECONDS / chunk_dur.max(0.1)).round() as usize).max(1);
                let start = self.chunks.len().saturating_sub(tail_chunks);
                let partial_audio = concat_chunks(&self.chunks[start..]);
                events.push(VadEvent::PartialReady(partial_audio));
            }
        } else if self.is_speaking {
            self.chunks.push(chunk.to_vec());
            self.total_samples += chunk.len();
            self.utterance_peak = self.utterance_peak.max(rms);
            self.silence_s += chunk_dur;

            let silence_timeout = if self.live_mode {
                LIVE_SILENCE_TIMEOUT_S
            } else {
                SILENCE_TIMEOUT_S
            };
            let effective_max_samples = if self.live_mode {
                self.max_phrase_samples
                    .min((LIVE_MAX_PHRASE_S * SAMPLE_RATE as f64).round() as usize)
            } else {
                self.max_phrase_samples
            };
            if self.total_samples >= effective_max_samples || self.silence_s >= silence_timeout {
                let buf_duration = self.total_samples as f64 / SAMPLE_RATE as f64;
                if buf_duration >= MIN_PHRASE_DURATION_S {
                    if let Some(ev) = self.emit_phrase(threshold) {
                        events.push(ev);
                    }
                } else {
                    self.reset_phrase();
                }
            }
        } else {
            if self.max_preroll_chunks > 0 {
                if self.preroll.len() == self.max_preroll_chunks {
                    self.preroll.pop_front();
                }
                self.preroll.push_back(chunk.to_vec());
            }
        }

        events
    }

    pub fn flush_on_stop(&mut self) -> Option<VadEvent> {
        let threshold = self.vad.threshold();
        if self.is_speaking {
            let buf_duration = self.total_samples as f64 / SAMPLE_RATE as f64;
            if buf_duration >= MIN_PHRASE_DURATION_S {
                return self.emit_phrase(threshold);
            }
            self.reset_phrase();
            return None;
        }

        if self.preroll.is_empty() {
            return None;
        }
        let pre_chunks: Vec<Vec<f32>> = self.preroll.drain(..).collect();
        let peak_rms = pre_chunks.iter().map(|c| chunk_rms(c)).fold(0.0_f32, f32::max);
        // Never flush pure-silence preroll to Whisper on stop — that is a primary trigger for
        // phantom "Thank you." / "See you soon." hallucinations.
        if peak_rms < threshold * NEAR_SILENCE_FACTOR {
            return None;
        }
        let audio = concat_chunks(&pre_chunks);
        let buf_duration = audio.len() as f64 / SAMPLE_RATE as f64;
        if buf_duration < MIN_PHRASE_DURATION_S {
            return None;
        }
        Some(VadEvent::PhraseReady {
            audio,
            peak_rms,
            threshold,
        })
    }

    fn emit_phrase(&mut self, threshold: f32) -> Option<VadEvent> {
        if self.chunks.is_empty() {
            self.reset_phrase();
            return None;
        }
        // Trim excess leading/trailing dead silence beyond 1 padding chunk (~250–500 ms) so
        // Whisper never receives 1.2 s of silent runway to hallucinate YouTube outros on.
        let active_gate = threshold * 0.85;
        let first_active = self.chunks.iter().position(|c| chunk_rms(c) > active_gate);
        let last_active = self.chunks.iter().rposition(|c| chunk_rms(c) > active_gate);
        let slice = match (first_active, last_active) {
            (Some(lo), Some(hi)) => {
                let start = lo.saturating_sub(1);
                let end = (hi + 2).min(self.chunks.len());
                &self.chunks[start..end]
            }
            _ => &self.chunks[..],
        };
        let audio = concat_chunks(slice);
        let peak_rms = self.utterance_peak;
        self.reset_phrase();
        Some(VadEvent::PhraseReady {
            audio,
            peak_rms,
            threshold,
        })
    }

    fn reset_phrase(&mut self) {
        self.chunks.clear();
        self.total_samples = 0;
        self.utterance_peak = 0.0;
        self.is_speaking = false;
        self.speech_s = 0.0;
        self.silence_s = 0.0;
        self.since_partial_s = 0.0;
    }
}

fn concat_chunks(chunks: &[Vec<f32>]) -> Vec<f32> {
    let total: usize = chunks.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);
    for c in chunks {
        out.extend_from_slice(c);
    }
    out
}

fn chunk_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
    (sum_sq / samples.len() as f64).sqrt() as f32
}

#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub text: String,
    pub no_speech_prob: f32,
    pub avg_logprob: f32,
}

fn normalize_hallucination_probe(text: &str) -> String {
    text.to_lowercase()
        .trim_matches(|c: char| matches!(c, ' ' | '.' | '!' | '?' | ',' | '"' | '\'' | '…'))
        .to_owned()
}

/// Remove known Whisper subtitle-credit artifacts (e.g. `"Субтитрувальниця Оля Шор"`) case-
/// insensitively (Unicode-aware) and collapse runaway 3+-consecutive phrase repetition loops.
fn scrub_segment_hallucinations(raw: &str) -> String {
    // 1. Strip exact Unicode-lowercased subtitle-credit markers (loop in case repeated).
    let mut text = raw.trim().to_owned();
    loop {
        let low = text.to_lowercase();
        // Safe byte-offset mapping only when lowercased byte lengths match; otherwise filter by words.
        let mut matched_any = false;
        for &credit in SUBTITLE_CREDIT_SUBSTRINGS {
            if let Some(pos) = low.find(credit) {
                // Verify byte boundaries exist on `text` (valid for Cyrillic/Latin 1:1 case maps).
                if text.is_char_boundary(pos) && text.is_char_boundary(pos + credit.len()) {
                    text.replace_range(pos..pos + credit.len(), " ");
                    matched_any = true;
                    break;
                }
            }
        }
        if !matched_any {
            break;
        }
    }

    // 2. Collapse consecutive 1..=6 word Whisper decoder loops when repeated >= 3 times in a row.
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return String::new();
    }
    let norm_words: Vec<String> = words
        .iter()
        .map(|w| normalize_hallucination_probe(w))
        .collect();

    let mut out: Vec<&str> = Vec::with_capacity(words.len());
    let mut i = 0usize;
    while i < words.len() {
        let mut collapsed = false;
        for n in 1..=6 {
            if i + n * 3 <= words.len() {
                let pat = &norm_words[i..i + n];
                if pat.iter().all(|w| w.is_empty()) {
                    continue;
                }
                let mut reps = 1usize;
                while i + (reps + 1) * n <= words.len()
                    && norm_words[i + reps * n..i + (reps + 1) * n] == *pat
                {
                    reps += 1;
                }
                if reps >= 3 {
                    // Drop the runaway repetition loop entirely if it's a multi-word hallucination
                    // (>= 2 words repeated 3+ times); for a single word repeated 3+ times keep one.
                    if n == 1 {
                        out.push(words[i]);
                    }
                    i += reps * n;
                    collapsed = true;
                    break;
                }
            }
        }
        if !collapsed {
            out.push(words[i]);
            i += 1;
        }
    }

    out.join(" ")
        .trim_matches(|c: char| matches!(c, ' ' | '\'' | '"'))
        .trim()
        .to_owned()
}

/// Apply near-silence gate, segment confidence gate, per-segment outro & subtitle-credit filter,
/// repetition-loop scrubber, and short-clip hallucination blocklist.
pub fn filter_segments(
    segments: &[Segment],
    audio_duration_s: f64,
    peak_rms: Option<f32>,
    threshold: f32,
) -> Option<String> {
    if let Some(peak) = peak_rms
        && peak < threshold * NEAR_SILENCE_FACTOR
    {
        return None;
    }

    let mut kept: Vec<String> = Vec::new();
    for s in segments {
        let t = s.text.trim();
        if t.is_empty() {
            continue;
        }
        // Unconditional high no-speech probability gate: Whisper itself says no speech was present.
        if s.no_speech_prob > NO_SPEECH_PROB_HARD_MAX {
            continue;
        }
        if s.no_speech_prob > NO_SPEECH_PROB_MAX && s.avg_logprob < AVG_LOGPROB_MIN {
            continue;
        }
        let scrubbed = scrub_segment_hallucinations(t);
        if scrubbed.is_empty() {
            continue;
        }
        // Drop known Whisper YouTube-outro hallucinations on any segment with elevated no-speech
        // probability or weak acoustic logprob (even inside longer multi-segment clips).
        let norm_seg = normalize_hallucination_probe(&scrubbed);
        if OUTRO_HALLUCINATIONS.contains(&norm_seg.as_str())
            && (s.no_speech_prob > 0.25 || s.avg_logprob < -0.55)
        {
            continue;
        }
        kept.push(scrubbed);
    }

    let text = scrub_segment_hallucinations(&kept.join(" "));
    if text.is_empty() {
        return None;
    }

    if audio_duration_s < 2.5 {
        let norm = normalize_hallucination_probe(&text);
        if HALLUCINATION_BLOCKLIST.contains(&norm.as_str()) {
            return None;
        }
    }

    Some(text)
}

/// Normalized mic level for the overlay's audio indicator (calibrated so normal
/// speaking volume lands around mid-bar).
pub fn level_meter(rms: f32) -> f32 {
    if !rms.is_finite() || rms <= 0.0 {
        return 0.0;
    }
    (rms / 0.012).powf(0.6).min(1.0)
}

/// Signed peak-preserving downsample: per bin, the sample with the largest
/// magnitude.
pub fn downsample_wave(block: &[f32], points: usize) -> Vec<f32> {
    if points == 0 {
        return Vec::new();
    }
    let n = (block.len() / points) * points;
    if n == 0 {
        return vec![0.0; points];
    }
    let bin_len = n / points;
    let mut out = Vec::with_capacity(points);
    for i in 0..points {
        let bin = &block[i * bin_len..(i + 1) * bin_len];
        let mut best = 0.0_f32;
        let mut best_abs = -1.0_f32;
        for &s in bin {
            let a = s.abs();
            if a > best_abs {
                best_abs = a;
                best = s;
            }
        }
        out.push(best);
    }
    out
}

/// Compute `(loud, tone)` voice features for one mic block.
/// - `loud`: RMS on a dB scale, -60 dB -> 0.0 .. -24 dB -> 1.0
/// - `tone`: Hann-windowed 1024-pt FFT spectral centroid (80..=5000 Hz) log-mapped
///   250 Hz -> 0.0 .. 3000 Hz -> 1.0; `0.5` when the block is too quiet (`rms <= 1e-3`).
pub fn voice_features(block: &[f32]) -> (f32, f32) {
    if block.is_empty() {
        return (0.0, 0.5);
    }
    let rms = chunk_rms(block);
    let loud = ((20.0 * (rms + 1e-9).log10() + 60.0) / 36.0).clamp(0.0, 1.0);
    if rms <= 1e-3 {
        return (loud, 0.5);
    }

    let m = block.len().min(FFT_N);
    let mut re = [0.0_f32; FFT_N];
    let mut im = [0.0_f32; FFT_N];

    if m == 1 {
        re[0] = block[0];
    } else {
        let denom = (m - 1) as f32;
        for (i, &sample) in block[..m].iter().enumerate() {
            let win = 0.5 * (1.0 - (2.0 * PI * i as f32 / denom).cos());
            re[i] = sample * win;
        }
    }

    fft_1024(&mut re, &mut im);

    let bin_hz = SAMPLE_RATE as f32 / FFT_N as f32;
    let mut weighted_sum = 0.0_f32;
    let mut mag_sum = 0.0_f32;

    for k in 0..=(FFT_N / 2) {
        let hz = k as f32 * bin_hz;
        if (80.0..=5000.0).contains(&hz) {
            let mag = (re[k] * re[k] + im[k] * im[k]).sqrt();
            weighted_sum += mag * hz;
            mag_sum += mag;
        }
    }

    let tone = if mag_sum > 0.0 {
        let centroid = weighted_sum / mag_sum;
        ((centroid / 250.0).log2() / 12.0_f32.log2()).clamp(0.0, 1.0)
    } else {
        0.5
    };

    (loud, tone)
}

/// Pure-Rust in-place radix-2 Cooley-Tukey FFT for `FFT_N = 1024`.
fn fft_1024(re: &mut [f32; FFT_N], im: &mut [f32; FFT_N]) {
    let mut j = 0_usize;
    for i in 1..FFT_N {
        let mut bit = FFT_N >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2_usize;
    while len <= FFT_N {
        let half = len / 2;
        let angle = -2.0 * PI / len as f32;
        let wlen_re = angle.cos();
        let wlen_im = angle.sin();

        let mut start = 0_usize;
        while start < FFT_N {
            let mut w_re = 1.0_f32;
            let mut w_im = 0.0_f32;
            for k in 0..half {
                let even = start + k;
                let odd = even + half;
                let t_re = w_re * re[odd] - w_im * im[odd];
                let t_im = w_re * im[odd] + w_im * re[odd];

                re[odd] = re[even] - t_re;
                im[odd] = im[even] - t_im;
                re[even] += t_re;
                im[even] += t_im;

                let next_w_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_w_re;
            }
            start += len;
        }
        len <<= 1;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn sine_wave(freq_hz: f32, amp: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| amp * (2.0 * PI * freq_hz * i as f32 / SAMPLE_RATE as f32).sin())
            .collect()
    }

    #[test]
    fn voice_features_440hz_vs_2000hz_centroid_sanity() {
        let low = sine_wave(440.0, 0.05, WAVE_BLOCK_SAMPLES);
        let high = sine_wave(2000.0, 0.05, WAVE_BLOCK_SAMPLES);

        let (loud_low, tone_low) = voice_features(&low);
        let (loud_high, tone_high) = voice_features(&high);

        assert!(loud_low > 0.5);
        assert!(loud_high > 0.5);
        // log2(440/250)/log2(12) ≈ 0.227; log2(2000/250)/log2(12) ≈ 0.837
        assert!(tone_low < 0.35, "440 Hz tone was {tone_low}");
        assert!(tone_high > 0.75, "2000 Hz tone was {tone_high}");
        assert!(tone_high > tone_low + 0.4);
    }

    #[test]
    fn quiet_block_returns_neutral_tone() {
        let silence = vec![0.0001_f32; WAVE_BLOCK_SAMPLES];
        let (loud, tone) = voice_features(&silence);
        assert!(loud < 0.05);
        assert!((tone - 0.5).abs() < 1e-6);
    }

    #[test]
    fn bounded_preroll_and_max_phrase_cap() {
        let mut seg = PhraseSegmenter::new(1.0, 2, 2.0);
        let quiet = vec![0.0002_f32; CHUNK_SAMPLES];
        for _ in 0..20 {
            let evs = seg.push_chunk(&quiet);
            assert!(evs.is_empty());
        }
        assert!(!seg.is_speaking());
        assert_eq!(seg.buffered_samples(), 2 * CHUNK_SAMPLES);

        // Now feed 5 chunks of loud speech (2.5 s) -> should hit 2.0 s max_phrase_s cap at chunk 4 (2 chunks preroll + 2 chunks speech = 2.0s)
        let speech = sine_wave(300.0, 0.05, CHUNK_SAMPLES);
        let mut emitted = Vec::new();
        for _ in 0..5 {
            emitted.extend(seg.push_chunk(&speech));
        }
        assert!(
            emitted
                .iter()
                .any(|e| matches!(e, VadEvent::PhraseReady { .. }))
        );
    }

    #[test]
    fn hallucination_gating_rules() {
        let segs = vec![Segment {
            text: "Thank you.".to_owned(),
            no_speech_prob: 0.1,
            avg_logprob: -0.2,
        }];
        // Near-silence gate
        assert_eq!(filter_segments(&segs, 1.5, Some(0.001), 0.003), None);
        // Short clip blocklist
        assert_eq!(filter_segments(&segs, 1.5, Some(0.05), 0.003), None);
        // Long clip keeps it
        assert_eq!(
            filter_segments(&segs, 3.0, Some(0.05), 0.003),
            Some("Thank you.".to_owned())
        );

        // Low confidence dropped
        let low_conf = vec![Segment {
            text: "real words".to_owned(),
            no_speech_prob: 0.8,
            avg_logprob: -1.5,
        }];
        assert_eq!(filter_segments(&low_conf, 3.0, Some(0.05), 0.003), None);

        // High no_speech_prob (> 0.80) dropped even when token logprob looks confident
        let high_nsp_outro = vec![Segment {
            text: "Thank you.".to_owned(),
            no_speech_prob: 0.85,
            avg_logprob: -0.25,
        }];
        assert_eq!(filter_segments(&high_nsp_outro, 4.0, Some(0.05), 0.003), None);

        // Multi-segment real speech strips phantom "See you soon." outro segment cleanly
        let mixed = vec![
            Segment {
                text: "That needs to change.".to_owned(),
                no_speech_prob: 0.05,
                avg_logprob: -0.18,
            },
            Segment {
                text: "See you soon.".to_owned(),
                no_speech_prob: 0.42,
                avg_logprob: -0.40,
            },
        ];
        assert_eq!(
            filter_segments(&mixed, 4.5, Some(0.05), 0.003).as_deref(),
            Some("That needs to change.")
        );

        // Slavic Whisper subtitle-credit & repetition-loop artifacts stripped cleanly
        let slavic_loop = vec![
            Segment {
                text: "Тестирам дали функционира. Субтитрувальниця Оля Шор Субтитрувальниця Оля Шор Субтитрувальниця Оля Шор".to_owned(),
                no_speech_prob: 0.10,
                avg_logprob: -0.35,
            },
            Segment {
                text: "Благодаря.".to_owned(),
                no_speech_prob: 0.45,
                avg_logprob: -0.40,
            },
        ];
        assert_eq!(
            filter_segments(&slavic_loop, 5.0, Some(0.05), 0.003).as_deref(),
            Some("Тестирам дали функционира.")
        );

        // Generic 3x multi-word decoder loop stripped cleanly
        let generic_loop = vec![Segment {
            text: "Hello world. test loop test loop test loop".to_owned(),
            no_speech_prob: 0.05,
            avg_logprob: -0.25,
        }];
        assert_eq!(
            filter_segments(&generic_loop, 4.0, Some(0.05), 0.003).as_deref(),
            Some("Hello world.")
        );
    }

    #[test]
    fn downsample_wave_preserves_peaks() {
        let mut block = vec![0.0_f32; 800];
        block[5] = -0.9;
        let ds = downsample_wave(&block, WAVE_POINTS);
        assert_eq!(ds.len(), WAVE_POINTS);
        assert!((ds[0] - (-0.9)).abs() < 1e-6);
    }

    #[test]
    fn live_mode_commits_on_short_pause_and_continuous_cap() {
        let speech = sine_wave(300.0, 0.05, FINE_CHUNK_SAMPLES);
        let silence = vec![0.0_f32; FINE_CHUNK_SAMPLES];

        // Batch mode: 0.5 s of silence (2 x 250 ms) must NOT commit yet
        let mut batch = PhraseSegmenter::new(1.0, 2, 30.0);
        for _ in 0..3 {
            batch.push_chunk(&speech);
        }
        assert!(batch.push_chunk(&silence).is_empty());
        assert!(batch.push_chunk(&silence).is_empty());

        // Live mode: same 0.5 s of silence (>= 0.45 s) commits immediately!
        let mut live = PhraseSegmenter::new(1.0, 2, 30.0);
        live.set_live_mode(true);
        for _ in 0..3 {
            live.push_chunk(&speech);
        }
        assert!(live.push_chunk(&silence).is_empty());
        let evs = live.push_chunk(&silence);
        assert!(
            evs.iter()
                .any(|e| matches!(e, VadEvent::PhraseReady { .. })),
            "Live mode should commit phrase after 0.5s pause"
        );

        // Live mode continuous speech flushes by LIVE_MAX_PHRASE_S (6.0 s = 24 x 250 ms)
        let mut live_cont = PhraseSegmenter::new(1.0, 0, 30.0);
        live_cont.set_live_mode(true);
        let mut committed = false;
        for _ in 0..24 {
            if live_cont
                .push_chunk(&speech)
                .iter()
                .any(|e| matches!(e, VadEvent::PhraseReady { .. }))
            {
                committed = true;
                break;
            }
        }
        assert!(committed, "Live mode should cap continuous phrase at 6s");
    }

    proptest! {
        #[test]
        fn block_assembler_conserves_sample_count(
            blocks in prop::collection::vec(prop::collection::vec(-1.0_f32..1.0, 0..1500), 0..30)
        ) {
            let mut asm = BlockAssembler::default();
            let mut input_total = 0_usize;
            let mut output_total = 0_usize;
            for b in &blocks {
                input_total += b.len();
                for chunk in asm.push(b) {
                    prop_assert_eq!(chunk.len(), CHUNK_SAMPLES);
                    output_total += chunk.len();
                }
            }
            let tail = asm.flush();
            output_total += tail.len();
            prop_assert_eq!(output_total, input_total);
            prop_assert_eq!(asm.buffered_len(), 0);
        }

        #[test]
        fn adaptive_vad_threshold_stays_within_bounds(
            sens in 0.1_f32..5.0,
            rms_seq in prop::collection::vec(0.0_f32..0.5, 1..50)
        ) {
            let mut vad = AdaptiveVad::new(sens);
            let clamped_sens = sens.clamp(0.5, 2.0);
            let min_t = VAD_THRESHOLD_MIN / clamped_sens;
            let max_t = SILENCE_THRESHOLD / clamped_sens;
            for rms in rms_seq {
                let t = vad.update(rms);
                prop_assert!(t >= min_t - 1e-7);
                prop_assert!(t <= max_t + 1e-7);
            }
        }
    }
}
