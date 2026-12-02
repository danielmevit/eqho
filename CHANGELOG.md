# Changelog

All notable changes to Eqho are tracked here.

Date format: `YYYY-MM-DD`.

## [Unreleased]

### Fixed
- **Legacy Python (`src/`):** First-time model downloads no longer fail with `TqdmKeyError` when Hugging Face passes a named progress bar (#2, thanks `@cha0t1cnu3tral`).

## [0.9.5] - 2026-12-01

Gradual Apple-style Liquid Glass overlay & blurred glass pill, broadcast Subtitles preset with live readability styles, compact single-row Language + hardware-aware Quality selector, streamlined 2-row Models cards with GPU/CPU grouping, in-window UI Zoom, stronger multilingual Whisper hallucination filtering, Linux `.deb` packaging, and optional privacy-first PostHog EU analytics.

### Added
- **Gradual Liquid Glass Overlay & Blurred Glass Pill:** Replaced on/off overlay blur with a 20-step perceptually smooth `Text Box Blur` slider (`Off` by default, `5%–100%`) using Windows 11 Composition blur + 16px rounded silhouettes, and added matching blurred glass depth inside both Dark and Light floating pills.
- **Broadcast Subtitles Preset & Live Readability Styles:** Added `Subtitles` (`Arial Bold`) alongside `Default`, `Glass`, `Compact`, and `My Preset`, with 3 pop-out `Subtitle Style` options (`Outline`, `Caption Box`, `Drop Shadow`) featuring crisp antialiased black text outlines; separated selectable preset tiles cleanly from the `Save as My Preset` / `Reset to Default` action bar.
- **Compact Single-Row Language & Hardware-Aware Quality Picker:** Paired `Language` and `Quality` on compact single rows in General → Speech (`Best — Distil Large v3`, etc.) automatically matching your GPU/CPU hardware, with a blue `seal-check` badge for the PC-recommended tier, a download icon + animated gliding arrow ONLY for un-downloaded tiers (disappearing once cached), and instant mid-download switching without clicking Cancel first.
- **Custom Vocabulary Info Tooltip & About Links:** Added a hover `ⓘ` explainer next to **Custom Vocabulary** with neutral placeholder examples; linked the version in `Settings → About` to the live changelog (`eqho.damt.xyz/changelog/`), added Terms & Privacy links, and linked all `Powered by` attributions (`whisper.cpp`, `Slint`, `Phosphor Icons`, `Rust`).
- **Linux `.deb` Packaging & Opt-in PostHog EU Analytics:** Added native Debian/Ubuntu `.deb` packages alongside `.AppImage` and `.tar.gz`, hardware-aware default for `Live Text Preview` (on for GPU, off for CPU), and strictly opt-in anonymous PostHog EU telemetry (`off` by default, GeoIP disabled, zero audio or text ever sent).

### Changed
- **Compact 2-Row Models Cards & GPU/CPU Subsections:** Grouped English and Multilingual speech models into `GPU` and `CPU` subsections with linked Quality tier pills, pruned redundant legacy unquantized `Base`/`Tiny` cards unless already cached, and moved metadata (`English · 1.5 GB`) + trailing GPU/CPU icon to the bottom-right of each card.
- **In-Window UI Zoom & Reorganized Overlay Settings:** `UI Zoom` (`100%–200%`) now scales controls smoothly inside your existing window bounds without resizing the window frame; reorganized `Settings → Overlay` into `Placement` followed by `Live Preview & Presets → Text Box → Pill` with subsection titles inside each card.
- **Selectable Read-Only History & Smarter Recovery:** Made transcript rows selectable for partial `Ctrl+C` (automatically clearing the `"Not pasted"` highlight when copied), and preserved mid-session Live click-away tails cleanly in the recovery banner.

### Fixed
- **Whisper Silence & Slavic Subtitle-Credit Hallucinations:** Trimmed dead trailing silence in `PhraseSegmenter`, prevented silent preroll flushes on stop, re-enabled internal Whisper timestamp segmentation (`no_timestamps = false`, `no_speech_thold = 0.55`, `entropy_thold = 2.2`), added unconditional `no_speech_prob > 0.80` rejection, and added a Unicode subtitle-credit + 3× repetition-loop scrubber across both final commits and live overlay previews (eliminating phantom `"Thank you."`, `"See you soon."`, `"Благодаря."`, and `"Субтитрувальниця Оля Шор"` loops).
- **Overlay Glass Reset & Preset Highlighting:** Fixed Glass blur getting stuck when resetting to Default, and ensured active overlay presets outline cleanly in Eqho's accent color.

## [0.9.4] - 2026-11-26

Live Overlay Preview on Screen, pure-vector dashboard wordmark, unified tray/window monogram icon, reliable kernel-level global hotkey & Onboarding Step 6 `Alt+Q` fix, streamlined Models & Settings organization, frosted interactive guide cards, and refreshed onboarding-style Microsoft Store assets featuring the real iridescent pill.

### Added
- **Native Rust Linux & macOS platform backends, overlays, and packaging (`0.9.x` cross-platform):**
  - Added `eqho-platform-linux` & `damt-platform-linux` (dynamic `libpulse-simple.so.0` PipeWire/PulseAudio 16 kHz capture & chimes, dynamic `libvulkan.so.1` GPU probe, `/proc/meminfo`, `wpctl`/`pactl` ducking, Wayland/X11 clipboard, X11 `XGrabKey`/`XTest` + Wayland `wtype`/`ydotool` fallback, XDG autostart, portal theme/notifications) plus native Linux X11/XWayland 32-bit ARGB floating iridescent pill overlay and `packaging/linux/build-rust.sh` + `.github/workflows/rust-linux.yml`.
  - Added `eqho-platform-macos` & `damt-platform-macos` (native CoreAudio `AudioQueue` 16 kHz capture & chimes, Metal / Apple Silicon GPU probe, Mach `host_statistics64` memory, `AVCaptureDevice` mic privacy, CoreAudio volume ducking, `NSPasteboard` concealed/transient clipboard, `NSWorkspace` focus tracking, `CGEventTapCreate` Toggle/Hold global hotkeys & `Cmd+V`/UTF-16 typing, LaunchAgent autostart) plus native non-activating `NSPanel` floating iridescent pill overlay and `packaging/macos/build-rust.sh` + `.github/workflows/rust-macos.yml`.
  - Upgraded `eqho-host` with Linux `.so` (`RTLD_GLOBAL`) & macOS `.dylib` (Metal/Accelerate) loading, cross-platform bundle library search (`Frameworks/`, `lib/`, `dlls/`), Unix streaming HTTPS model downloads (`curl`/`wget`) with live progress & cancel, Slint-native cross-platform hotkey capture, and Metal/Vulkan driver readouts.
- **Live Overlay Preview on Screen:** Added a `Live Preview on Screen` toggle (on by default) in `Settings → Overlay` that shows Eqho's real topmost floating iridescent pill, frosted Acrylic live transcript box, and under-pill bar with a live simulated voice waveform while you adjust sliders, theme, opacity, or position — hiding cleanly as soon as you leave or start dictating.
- **Separated Engine & Driver diagnostics (`Settings → About`):** Split the `About` readout into clean **Engine** (`whisper.cpp 1.8.4`) and **Driver** (`Vulkan · <GPU Name>` or `CPU · N threads`) rows while keeping `Inference Engine` (`Auto · GPU · CPU`) inside `Settings → System` with a subtle clickable `Engine: Auto` shortcut in the Models section header.
- **Refreshed Microsoft Store listing assets:** Updated all 6 Store presentation slides and Poster Art to showcase Eqho `0.9.4` captures, the real `eqho_core::pillfx` iridescent listening pill (both Dark and Light), and onboarding-style feature walkthrough copy.

### Changed
- **Pure-vector dashboard wordmark & real tray window icon:** Replaced the downscaled bitmap `eqho` header logo with native Slint vector `Path` geometry (`EqhoWordmark`) for razor-sharp rendering at every DPI, and replaced the legacy `qh` dashboard/taskbar window icon with Eqho's real two-tone blue tray monogram (`logo_64_dark.png` / `logo_64_white.png`).
- **Streamlined Models tab & calm color hierarchy:** Removed the top `Inference Engine` and duplicate `Storage` cards from Models, hid the top-right download icon once a model is cached, introduced a sliding blue arrow download animation with inline single-line stats beside `Cancel`, highlighted the active model with a filled Eqho-blue `Active` button and crisp `1px` solid blue outline, and kept secondary actions (`Select`, `Download`, `Delete`, `Cancel`) calm neutral outline buttons.
- **Frosted glass Interactive Guide cards & unified tooltips:** Upgraded the 4-step floating guide card to strong-blur translucent glass (`blur_snapshot_strong`) matching the active theme with a crisp solid dark rim, tightened General's bento grid to symmetrical `10px × 10px` gutters, removed neon green from Onboarding Steps 4–6 in favor of clean blue outlines and a compact top-right download status pill, and replaced `"Made with Slint"` in the Store trial footer with clickable **`Made by damt.xyz`** (keeping `"Made with Slint"` in `Settings → About`).

### Fixed
- **Linux 0.9.4 live-hardware fixes (Ubuntu GNOME Wayland + PipeWire + Intel UHD 620 Vulkan):**
  - Fixed instant `SIGSEGV` in `XCloseDisplay()` on every Dashboard and first-run Onboarding open (`damt-platform-linux/src/linux.rs` was dropping/`dlclose`-ing `libXrandr.so.2` before `XCloseDisplay` invoked `XRRCloseDisplay`); cached dynamic `libX11`/`libXrandr`/`libXtst`/`libXext`/`libvulkan`/`libpulse` handles in process-lifetime `OnceLock`s across `damt-platform-linux`, `eqho-platform-linux`, and `eqho-overlay`.
  - Fixed first-run Unix model downloads failing with `curl: (23) client returned ERROR on write` (`eqho-host/src/downloader.rs` now calls `create_dir_all(target.parent())` and uses a PID-unique temp file before invoking `curl`/`wget`).
  - Added built-in native `libX11.so.6` `CLIPBOARD` selection owner & reader in `eqho-platform-linux/src/clipboard.rs` so clipboard copy/paste works out of the box on stock Ubuntu Wayland (via Mutter's XWayland clipboard bridge) and X11 without `wl-copy`/`xclip`/`xsel`.
  - Added native `libpulse.so.0` source enumeration in `eqho-platform-linux/src/audio.rs` so PipeWire microphones appear in `--smoke` and the mic selector without requiring `pactl`, and fixed `LinuxVolumeControl::is_supported()` probing `wpctl --help` instead of unsupported `wpctl --version`.
  - Added automatic GNOME Wayland global hotkey registration (`gsettings` `org.gnome.settings-daemon.plugins.media-keys` custom keybinding pointing to `<current_exe> --toggle` over Unix domain socket IPC, GVariant-quoted so paths without `EQHO_CONFIG_DIR` work out of the box) + second-instance `show`, skipped bogus Wayland `_NET_ACTIVE_WINDOW` focus restores, and prevented integrated UMA GPUs (e.g. Intel UHD 620 exposing 23 GiB shared system RAM as `DEVICE_LOCAL`) from being misclassified as discrete GPUs recommending `distil-large-v3` (now recommends `small.en-q5`/`small-q5`, matching Windows DXGI).
  - Upgraded model recommendations globally across Windows, macOS, and Linux (`eqho-core::modelpick::HardwareSpecs` + `HardwareTier`) to probe real PC specs (discrete GPU dedicated VRAM / Apple Silicon Metal working set while excluding integrated x86 iGPUs on all 3 OSes, CPU logical threads, AVX2/ARM64 SIMD, and available RAM) before placing `"Recommended for this PC"` on any model card (and removed the hardcoded `, recommended` tag from `distil-large-v3`'s metadata).
  - Upgraded Wayland auto-paste (`portal_input.rs` + `clipboard.rs` + `injector.rs`) with a dedicated `eqho-portal-session` worker combining `org.freedesktop.portal.Clipboard` v1 (`RequestClipboard`, `SetSelection`, live `SelectionTransfer`/`SelectionWrite`/`SelectionWriteDone`, `SelectionRead`) with `org.freedesktop.portal.RemoteDesktop` v2 (`persist_mode = 2` + saved `restore_token`) and automatic `NotifyKeyboardKeysym` direct typing fallback when clipboard access is off — bypassing Mutter 50's unfocused XWayland clipboard block so dictated text actually inserts at the cursor across Wayland apps and terminals.
  - Brought `eqho-overlay/src/linux.rs` to full parity with Windows: upward-growing live transcription panel above the pill, hover-reveal & pinnable under-pill interactive control bar (`✕`, live timer/`Writing…`, language picker, `Batch`/`Live`, pin, `✓`), searchable 99-language popup menu with flag bitmaps and peeking recent-language chips, and floating failed-paste recovery card (`Show text` / `Copy` / `Discard`) — rendered at native HiDPI with dynamic Cairo + Pango and non-activating `override_redirect` windows.
- **Onboarding Step 6 `Alt+Q` typing `'q'` instead of activating dictation:** Upgraded `HotkeyMode::Toggle` on Windows to register a kernel-level Win32 `RegisterHotKey` (`MOD_NOREPEAT`) with a `WH_KEYBOARD_LL` + `TrackedModifiers` fallback, retried hotkey registration on Step 6 entry, and added a Slint `FocusScope { capture-key-pressed }` guard around Step 6's test text box so `Alt+Q` reliably activates dictation and never leaks `'q'` into the box.

## [0.9.3] - 2026-11-25

Obsidian-charcoal dark palette unified across the entire dashboard, real Gaussian-blurred dashboard backdrop behind the Settings modal, concentric rounded-square icon geometry, active-only top-bar tab icons, flush Win11 overlay silhouettes, and post-install dashboard auto-launch.

### Added
- **Real blurred dashboard backdrop behind Settings modal:** Opening Settings now captures the live dashboard framebuffer via `Window::take_snapshot()` and applies a fast pure-Rust 3-pass separable blur so background elements melt smoothly behind the modal (and refresh live if you switch themes while Settings is open).
- **Post-install dashboard launch:** Inno Setup's post-install launch now runs `Eqho.exe --open-dashboard` so fresh installs and upgrades immediately surface the dashboard while Windows sign-in autostart stays quiet in the tray.

### Changed
- **Unified obsidian-charcoal dark theme:** Promoted the richer `#121215` → `#17171B` → `#202026` → `#282830` Settings modal dark palette to the entire dashboard (`tokens.toml`).
- **Active-only TopBar tab icons & neutral utility state:** The center floating capsule now shows the Phosphor icon only on the currently selected tab while unselected tabs stay clean text-only (GatherOS style); active TopBar utility icons use a calm neutral highlight so the blue outline belongs exclusively to downloaded models.
- **Concentric rounded-square icon buttons:** Updated model-card download/status icons (`28×28`, `8px` radius, crisp `1.5px` blue outline for all downloaded models) and TopBar utility icons (`9px` radius) to echo the rounded-rectangle cards and `×` close buttons.

### Fixed
- **Under-pill bar true pill silhouette & flush Win11 Acrylic corners:** Removed DWM Acrylic from the 13px pill-shaped underbar so square compositor corners never bleed behind its pill border; applied native Win11 `DWMWCP_ROUND` (`8px`) clipping matching the drawn `8px` radius on the live transcript box, language popup, and recovery card.
- **Settings modal title alignment:** Anchored `ScrollArea`'s inner layout to `x: 0px` so Settings modal section titles align to the exact pixel with the grouped cards below.

## [0.9.2] - 2026-11-25

Unified Phosphor Icons across the dashboard, GatherOS-inspired floating top bar and centered tabbed Settings modal, interactive 4-step section guide cards, icon hover tooltip pills, dark-mode depth refinement, Windows 11 Acrylic frosted live transcript overlay, model-selection loading fix, and automatic background-app close during installer upgrades.

### Added
- **Unified Phosphor Icons (MIT):** Embedded `assets/fonts/Phosphor.ttf` and replaced hand-drawn icon paths across the TopBar, Models, History Trash button, Settings sidebar, and interactive guide cards.
- **Centered tabbed Settings modal popup:** Clicking the Settings gear now opens a centered rounded modal over a dimmed backdrop (dismiss via `×`, `Esc`, or clicking outside) with a left Phosphor icon-tab sidebar separating **Appearance**, **Dictation**, **Overlay**, **System**, **Data & Trash**, **License** (Microsoft Store builds), and **About**.
- **Interactive 4-step section walkthrough cards:** Separate from initial first-time setup, a dark floating bottom-left guide card (`1/4`–`4/4`) introduces **General**, **Models**, **History & Trash**, and **Settings** live as you step through — triggered once after onboarding or anytime via the top-right compass icon or Settings → About.
- **Floating hover tooltip pills:** Graphical/icon-only controls across the dashboard (`Interactive guide`, `Dark mode`/`Light mode`, `Settings`, Model status icons, and row/modal `×` buttons) now show compact dark hover tooltips positioned cleanly above all layers.

### Changed
- **GatherOS-inspired TopBar & unified button geometry:** Promoted the floating 3-tab center capsule (`General · Models · History`, no top-bar search button), toned down the left `eqho` wordmark and right borderless utility icons, upgraded buttons and dropdowns to sleek `9px` rounded corners with downward chevron indicators, and kept capsule pill styling on multi-option segmented controls.
- **Dark-mode depth hierarchy & calm active model outline:** Stepped nested cards (`ModelCard`, `SettingsGroup`, `TabList`, dropdowns) progressively lighter as you move deeper inside dark surfaces (`#0A0A0B` → `#151517` → `#1F1F23`/`#24242A`), and replaced the loud full-blue active model card border with a subtle grayish-white outline.
- **Stronger frosted Acrylic live transcript box & crisp regular-weight overlay language menu:** Upgraded the floating live transcript box (and underbar/language popup/recovery card) to Windows 11 `ACCENT_ENABLE_ACRYLICBLURBEHIND` with full-opacity text and a `1px` glass border so it pops off any background; removed bold weights and fixed GDI gamma bloat in the under-pill language menu so all rows render in crisp regular weight.

### Fixed
- **Cached model stuck showing "Downloading…" after Select:** Separated in-memory `loading_key` from network `downloading_key` and emitted `"Ready"` after `preload_model()` / `ensure_model_loaded()` completes so selecting an already-downloaded model never falsely displays a downloading state or Cancel button.
- **Inno Setup in-place upgrade background-close hang:** Added a `PrepareToInstall` hook in `installer-rust.iss` that terminates any running tray-only `Eqho.exe` (and its `--model-host` child) cleanly before extracting updated files.

## [0.9.1] - 2026-11-25

Dashboard polish, History Trash bin with configurable retention, floating failed-paste recovery card, snappier Live dictation cadence, pure-vector HiDPI wordmark, and refined frosted overlay visuals.

### Added
- **History Trash bin & configurable retention:**
  - Soft-delete single items or Clear All to **Trash** with inline confirmations instead of instant permanent deletion, plus a trash-can **`Trash (N)`** toolbar button to **Restore**, **Delete forever**, or **Empty Trash**.
  - Added **Trashed Data Retention** (`7 / 14 / 30 / 90 days / Never`, default `30 days`) with an **Open Trash →** link under Settings → System and automatic expired-item cleanup on startup.
  - Failed-paste dictations are always saved into History with a subtle yellow border and `"Not pasted"` badge, and clicking **Copy** gives per-row Eqho-blue **`Copied`** feedback.
- **Searchable Language dropdown & cancellable model downloads:**
  - Clicking the **Language** dropdown opens a live Search bar pinned at the top of the list filtering all 99 languages by name or code.
  - Added a **Cancel** button on active model downloads that immediately aborts transfer and cleans up partial temp files.
- **Floating failed-paste recovery card & redesigned recovery banner:**
  - When automatic paste cannot target a window, a compact frosted-glass recovery card appears at the pill's screen position with **Show text**, **Copy**, and **Discard**.
  - Dashboard recovery banner redesigned with a neutral-warm surface, yellow status dot only, 3-line scrollable clamped preview, and fixed-height bottom actions (**Copy**, **View in History**, **Dismiss**).
- **Clear active Engine display & clickable Website link:** Settings → About Eqho now shows the exact active backend and GPU or CPU thread count (e.g. `GPU (Vulkan — NVIDIA GeForce RTX 3060) · whisper.cpp 1.8.4`), author `damt.xyz`, and a clickable `damt.xyz` website link.
- **Mic Sensitivity percentage readout:** General → Audio Input displays both tier and exact percentage (e.g. `Normal (100%)`).

### Changed
- **General tab layout:** Pinned a sleek narrow left column (`Audio Input` + `Hotkey`) so the wider right column (`Speech` + `Behavior`) scrolls independently.
- **Models tab layout & icon-led states:** Paired `Inference Engine` and `Storage` side-by-side at the top; replaced text/green status pills with clean circular icon states (muted grey clickable download arrow with standard neutral hover, animated 3-dot Eqho-blue indicator while downloading, and Eqho-blue download icon with blue outline when downloaded/active).
- **Settings tab layout, capsule segmented buttons & Light-theme sliders:** Placed `Appearance` cleanly at the top of the left column alongside `Dictation Extras + About Eqho` to match `System + Overlay` on the right; unified all segmented selectors (`TabList`) with the rounded capsule pill style of the main navigation bar; added a light-to-navy blue gradient on Light-theme slider tracks.
- **Header wordmark & icon polish:** Replaced the raster header logo with a 4× HiDPI pure-vector SVG wordmark and thinned the top-right theme and Settings icon strokes.
- **Overlay visuals & snappier Live dictation:**
  - Slimmed the under-pill control bar narrower than the pill (removed bar flag icon, regular font weight, translucent hover elevation from `72%` to `88%`), applied subtle frosted blur behind the text preview panel, control bar, and recovery card, and made the listening pill more solid by default (`95%`).
  - Tightened Live delivery segmentation (`250 ms` chunks, `0.45 s` pause commit, `3.5 s` soft dip / `6.0 s` continuous flush) so Live words type into the target app without multi-second lag.

### Fixed
- **Uniform button heights:** Fixed `Button` vertical stretching so `Download`, `Copy`, and action buttons never stretch to match taller sibling cards or banners.
- **Active + Downloading state conflict:** Fixed `Models` cards where the selected model could simultaneously display as both Active and Downloading before finishing.

## [0.9.0] - 2026-11-24

Ground-up Rust + Slint 1.19 rewrite: ~14 MB installer, ~3.4 MB idle RAM, ~38 ms startup, ~4× faster Vulkan transcription, Deep Navy Blend dark theme, hover/pinnable under-pill controls with Batch/Live delivery, clean-PC multi-threaded CPU + Q5 models, and Microsoft Store MSIX packaging.

### Added
- **Full Rust + Slint 1.19 rewrite (`Eqho.exe`, static CRT, ~14 MB Inno Setup 6 installer — down from ~250 MB):**
  - ~3.4 MB idle private RAM, ~38 ms tray startup, ~0.25–0.38 s RTX 3060 Vulkan transcription (~4.2× faster than 0.8.11) with 1.39% WER on LibriSpeech and real `no_speech_prob` / `avg_logprob` confidence gating.
  - Out-of-process `--model-host` child running `whisper.cpp 1.8.4` with cross-vendor Vulkan GPU acceleration (NVIDIA, AMD, Intel) and multi-threaded CPU fallback.
- **Clean-PC multi-threaded CPU DLLs & 4 quantized Q5 models:**
  - Clean-PC CI workflow (`.github/workflows/rust-windows.yml`) builds `whisper.cpp v1.8.4` with `-DGGML_VULKAN=ON -DGGML_OPENMP=OFF -DGGML_CPU_ALL_VARIANTS=ON -DGGML_BACKEND_DL=ON` and static CRT (`/MT`) — unlocking multi-core CPU speed on clean Windows PCs without VC++ Redistributable, while keeping an automatic `OPENMP=1` thread-clamp safeguard for third-party DLLs.
  - Added 4 compact **Q5 quantized GGML models** (`Base Q5` 60 MB, `Small EN Q5` 190 MB, `Small Q5` 190 MB, `Large v3 Turbo Q5` 574 MB) alongside full-precision models, plus an **Inference Engine picker** (`Auto / GPU (Vulkan) / CPU`) in the Models tab and live byte-level download speed & ETA.
- **Native Win32 layered pill, under-pill hover/pin micro-bar & Batch/Live delivery mode:**
  - Per-pixel alpha iridescent dictation pill & translucent upward-filling live preview panel (`eqho-overlay`) with zero focus stealing, multi-monitor following (`Follow active window` / `Follow mouse cursor` / `Primary monitor`), and `Live Text Preview` toggle.
  - **Under-pill hover-reveal / pinnable micro-bar** for quick controls right beneath the listening pill, plus selectable **Batch / Live** text delivery mode.
- **Dark-mode Deep Navy Blend theme & accent-only brand system:**
  - **Deep Navy Blend (`#1A489B`)** dark theme with bright `#58A6FF` hairline accents, inset focus rings, and `#1A489B → #58A6FF` progress gradients alongside Light and System themes.
  - Replaced full-fill semantic warning/status boxes with neutral cards + `3px` accent-only rails and status dots, codified in `docs/ai/BRAND_STYLE_GUIDE.md`.
- **Redesigned 6-step Onboarding & HiDPI vector SVG flags:**
  - Crisp 4× HiDPI (`84×56`) vector SVG flags rendered via `resvg` for all 99 Whisper languages (13 hand-tuned, 20 strong, 66 experimental).
  - **Refresh devices** button on microphone step, 4 hardware-matched model cards with clickable Hugging Face links + Copy link, exclusive checkmarked audio-ducking cards, compact persistent background download bar with ETA, 6-part segmented blue step strip, and Step 6 **Readiness Checklist** + live dictation test box.
  - Card-integrated uppercase section headers with `1px` dividers across General, Models, Settings, and Onboarding.
- **24-bit and 32-bit integer WASAPI PCM capture & chime playback** (supporting studio USB audio interfaces alongside 16-bit PCM and 32-bit float).
- **Full `0.8.11` settings & history parity:** UTF-8 BOM + lenient type coercion across all 31 settings keys, local-timezone History timestamps and day filters, Custom Vocabulary / Replacements / Paste Rules placeholders with inline save confirmation, one-time slow-model hint (`>6 s`), active model in window title, and DPI work-area window clamping above the taskbar.
- **Microsoft Store MSIX packaging & 15-day free trial (`--features store`):**
  - Complete MSIX pipeline (`packaging/windows/AppxManifest.xml`, pure-ASCII `build_msix.ps1`, `generate_assets.py` + 48 deterministic PNG logo assets) declaring `runFullTrust`, `microphone` DeviceCapability, and `EqhoStartup` startup task.
  - Compile-time `--features store` gate keeping direct downloads 100% license-free; WinRT `StoreContext` MTA license queries, atomic offline `license.json` cache, 4-hour + OS-resume re-checks, flaky-Store guard, `IInitializeWithWindow` purchase dialog, quiet dictation suspension on `TrialExpired`, calm trial footer / expired banner UI with `"Made with Slint"` attribution and zero GitHub links, and isolated `--demo-dashboard --demo-license=<state>` testing.

### Fixed
- **Dropped & slow dictations:** fixed `worker_loop` stop drain (no longer aborts when queued chunks cross `PARTIAL_INTERVAL_S`) and flushed residual `<500 ms` `BlockAssembler` audio cleanly on stop; switched live turbo/distilled decoding to fast greedy (`beam_size = 1`, `best_of = 1`), cutting RTX 3060 latency from ~8 s down to ~0.25–0.38 s.
- **Text injection & focus reliability:** added chunked 16-char Unicode typing with `VK_RETURN`, 20 ms focus/modifier settle delay, 200 ms clipboard restore delay, `AttachThreadInput` Win32 focus restoration, and immediate live-panel clear/hide so stale text never flashes above the pill.
- **Deadlocks & hotkey edge cases:** resolved re-entrant settings-lock deadlock on background model download completion; paused global hotkey during hotkey capture; swallowed matched `WH_KEYBOARD_LL` hotkey down/up events (`LLKHF_ALTDOWN`); short-circuited self-window focus restore for Step 6 testing.

## [0.8.11] - 2026-10-17

The dictation pill: it moves with your voice, and you can size and tune it.

### Added
- **A grey example in the empty Custom Vocabulary box** shows what you can add there (it is never saved).
- **The pill moves with your voice, like water.** While you speak, its lines rise into soft, flowing swells — taller
  when you're louder, a little livelier with a higher voice — and settle into calm, nearly flat lines when you
  pause. Eqho still hears and transcribes exactly the same audio.
- **Pill and text box settings** (Settings → Overlay): pill size (60–140 %), pill see-through and text box
  see-through, each from Solid to Clear. The pill is now 20 % smaller by default; the text box looks as before.

### Fixed
- **Choosing another model highlights it right away** in the Models tab (the highlight used to stay on the old model).
- **Dictations stay out of Windows clipboard history.** Eqho marks the text it pastes as private, so it doesn't
  pile up in Win+V or sync to the cloud clipboard — and the history service can no longer get in the way of the
  paste (the last rare cause of a dictation typing nothing).

### Changed
- **Calmer spacing:** one even gap between columns and between rows of cards (14), a little less than the room at
  the window edge (16) — the same at any number of columns, so cards never blend together.

## [0.8.10] - 2026-10-17

First launch, the right speech model for every PC, and no more missing dictations.

### Added
- **First-time setup.** The first time you start Eqho, a short setup helps you pick your language and microphone,
  shows that the microphone hears you, and asks before downloading the speech model. It also asks whether to turn
  other sounds off while you dictate, and lets you try dictating right away. Nothing is downloaded until you agree.
  You can run it again any time from About. People upgrading from an earlier version don't see it.
- **Low-memory warning.** If your computer is short on free memory for the speech model you picked, Eqho says so in
  plain words and suggests closing some programs or picking a smaller model. A load that fails for lack of memory
  says exactly that instead of a technical error.
- **The right speech model for your PC.** A new install picks a model that is fast on the computer it runs on: with
  a suitable graphics card the accurate large model, without one a small fast model (Distil Small EN for English,
  Small for other languages). On an older 4-core laptop your words appear about 3 seconds after you stop instead of
  about 14 (about 2.5 instead of 10 on an 8-core processor), with slightly more mistakes. Laptops are up to twice as
  slow on battery — plug in for full speed. The Models tab marks the model recommended for your PC and says, in one line at the top,
  whether models run on your graphics card or on the processor.
- **A tip when your model is slow.** If the model you use takes more than 6 seconds per sentence and a faster one
  suits your PC better, Eqho tells you once (per model) where to switch. It never changes your model by itself.
- **Version details in Eqho.exe.** Right-click → Properties → Details shows Eqho's name and version, like any normal
  Windows program.

### Fixed
- **Dictations no longer go missing now and then.** Before pasting, Eqho sent "key released" signals for keys that
  weren't pressed — including Alt, which can make a window jump to its menu and swallow the paste. On a busy desktop
  about 1 in 7 dictations typed nothing (measured 2026-10-16, also in 0.8.9 and earlier). Eqho now only releases keys
  that are really held down: 40 of 40 test dictations pasted.

- **The window fits your screen.** On laptops with high display scaling (e.g. 1080p at 150 %) the window could reach
  behind the taskbar, hiding the setup's Next button. The window now fits the space above the taskbar at any scaling
  and zoom, setup's Skip / Back / Next always stay visible, and no text is cut off or overlapping even at the
  smallest window size.

- **Tabs open much faster.** The dashboard redrew itself dozens of times while a tab settled; now it draws once, and
  the other tabs are prepared in the background right after the window opens, so switching tabs is instant
  (Models used to take about 5 seconds the first time).
- **The "English-only model" note under the language picker reads properly** — left-aligned, in the warning colour,
  and it names the model to pick for your language on your PC.
- **A failed model download can be retried** with a "Try again" button (also on the selected model), and the message
  says to check the internet connection instead of "check logs".

### Changed
- **Tighter, adaptive spacing between columns** — clearly smaller than the outer margin, and smaller again when the
  window shows two columns instead of three.
- Changing the hotkey shows "Press your new keys…" in the normal blue instead of an alarming red.
- **Other sounds are no longer muted unless you say so.** New installs ask during setup; your current choice stays.
- Developer checks run in a temporary folder and never touch your Eqho settings or log.
- Eqho no longer looks for models in a fixed developer folder (`D:\EqhoModels`); models go to the standard folder
  unless you pick one.

## [0.8.9] - 2026-10-16

Reliability, slow PCs, a test system, and the AMD/Intel engine in the Windows downloads.

### Fixed
- **Sound never stays muted.** If the speech model fails to load or a dictation goes wrong, Eqho now always turns
  your volume back up, hides the overlay and resets the tray icon.
- **Slow PCs no longer lose what you said.** After you stop, Eqho turns your sound and the microphone back right
  away, shows "Writing it down…", and types the text into your window as soon as it is ready — even if that takes a
  minute. Before, on PCs that need more than about 5 seconds, the text was lost or showed up in your next dictation.
  Pressing the hotkey while it is still writing tells you so instead of starting over. Only a truly stuck engine
  gives up, and then Eqho says so and suggests a smaller model.
- **No stale text after a timeout.** The speech engine can no longer hand back the previous dictation's text after a
  timeout, and the first model download no longer times out while it is still downloading.
- **Choosing another model no longer crashes** the dashboard.
- **Settings are saved safely.** No more half-written settings file; if the file is locked Eqho retries, and a
  damaged file is set aside as `settings.json.bad` so the app still starts.
- **Settings saved by Notepad no longer reset.** A settings file saved as "UTF-8 with BOM" was treated as damaged.
- **Custom Vocabulary now also works with the AMD/Intel engine** (it was ignored there).
- **macOS: dictation pastes again** (it pressed Ctrl+V instead of Cmd+V). On every system your old clipboard comes
  back a moment later, and only if it still holds the dictation; a picture or file on the clipboard is no longer
  wiped to empty.
- **Linux AppImage:** "Start with system" now points at the AppImage itself instead of a temporary folder.

### Added
- **Opening Eqho again shows it.** Clicking the Eqho icon while it is already running now opens its window,
  instead of a box telling you to look in the system tray.
- **Clear microphone messages.** If Windows is blocking the microphone, Eqho says so in plain words and opens the
  right Windows settings page; if there is no microphone, it tells you how to pick one.
- **AMD and Intel graphics on Windows.** The Windows downloads now include the second engine (whisper.cpp with
  Vulkan). "Auto" uses it for AMD and Intel graphics cards that have their own memory (2 GB or more) when the
  processor supports it (AVX2). Laptops with only built-in graphics use the processor instead — on an Intel UHD 620
  laptop that was about 1.6× faster. If the engine can't start, Eqho quietly uses the standard engine for that
  session. Its speech models are kept in Eqho's model folder like the others.
- **Test system** for developers: accuracy/speed benchmark on public recordings, an end-to-end dictation test, a
  button walker for every screen, and small checks for each fix (see `docs/ai/TESTING.md`).

### Changed
- **Privacy:** your dictated text is no longer written to `eqho.log` (only how long it was).
- **Steadier downloads:** release builds use the exact library versions Eqho is tested with, built on Python 3.13
  with current GitHub Actions (third-party ones pinned to exact versions). Release titles read "Eqho vX.Y.Z".
- README and website describe the engines as they really ship.
- **No live preview on slow PCs.** When one transcription takes longer than a moment, Eqho skips the
  words-while-you-talk preview, so you wait once instead of twice.
- **A bit faster without a graphics card:** the processor engine now uses all your processor cores (about 10%).
- Dashboard texts wrap instead of being cut off, at any window size and zoom (a new automatic check in the screen
  test catches cut-off text); plainer wording for Custom Vocabulary ("Names and special words Eqho should know")
  and in About. The log shows how long each dictation took to transcribe.

## [0.8.8] - 2026-07-14 (continued — content restructure)

The three sections now answer three different questions (Daniel's plan review): General = *how do I dictate*, Models = *what does the transcribing*, Settings = *the nit-picky rest*.

### Changed
- **General rebuilt around four sections** — AUDIO INPUT (microphone + sensitivity, moved next to the mic), HOTKEY, SPEECH (language + custom vocabulary — vocabulary stays in General per Daniel), BEHAVIOR (auto-format, sound feedback, save history, paste mode). **All model/engine UI removed from General** — the Models section owns it, and the active model already shows in the window title.
- **Models gained** the Inference Engine picker (moved from General) and a Model Storage row (cache path + Open Folder).
- **Settings gained** DICTATION EXTRAS (remove fillers, voice commands, text replacements, per-app paste rules — editors included) and SYSTEM (volume while speaking, start with Windows), all moved out of General.
- **One shared responsive grid** (`TabBase._columns`) now lays out every multi-column section — identical column widths, gutters and label offsets across all pages, 1/2/3 columns by breakpoint.
- History: page size 20 (40 still felt chunky); the search field's grey placeholder actually shows now (CTkEntry silently disables placeholders when a textvariable is attached — removed it, reads the widget directly).

## [0.8.8] - 2026-07-14

The dashboard, restructured: top pill navigation + Phosphor icons (structure from Daniel's ref/ui — Eqho's own palettes, warmth from the accent blue).

### Changed
- **Sidebar → top bar.** Logo left; a **centered pill nav** with the three main sections — General, Models, History — each with a Phosphor icon, the active segment an accent-filled pill; top-right: a **sun/moon theme toggle** (one click flips light↔dark) and a **gear** opening the Settings view. No search — deliberately.
- **Settings view (gear)** hosts everything that isn't a main section: Theme (Light/Dark/System — System still lives here after the quick toggle), the full **Overlay** controls, and **About**, embedded as icon-labeled sections. Old deep-links (`--tab=overlay/about`, tray) transparently alias to it.
- **Phosphor Icons** (phosphoricons.com, MIT) vendored as a TTF in `assets/fonts` — auto-registered by the existing font loader, rendered as text glyphs: crisp at any UI zoom, theme-colorable. Tab headers now carry accent-colored icons; credits updated.
- Content area is full-width (no sidebar), so the responsive grid gets more room at every window size.
- **Polish round (Daniel's review):** nav segments paint their rounded pill correctly in every state (CTk "transparent" labels don't repaint when the parent fill changes — labels now get explicit backgrounds), and the end segments are inset past the outer pill's corner curve so nothing rectangular pokes through the border (screenshot-verified this time); segment↔border spacing is now a uniform 6px on every side (pill 40px/r20, segments 28px/r14 — the nesting math is in the code comment). New `docs/RUN-DEV.md`: how to run the dev version from source without installing. Nav round 3: fully-round capsules (corner radius 999) for segments AND the container, doubled inner padding (pill 50px, segments 34px, uniform 8px gaps — clearance math updated); theme/gear circles hug each other and the window edge; the model·hotkey·language status line moved OUT of the pages INTO the top bar next to the icons (compact format, auto-hides when the window is too narrow to fit beside the centered pill; tabs refresh it via ctx.refresh_status); default window 940×560. Round 4: segment icons sit closer to their labels; the global-settings line (model · hotkey · language · mode) moved into the WINDOW TITLE — "Eqho Dashboard — Distil Large v3 · Alt+Q · EN · toggle" — freeing the bar (collision auto-hide machinery removed); the nav is now RENDERED AS ONE SUPERSAMPLED PIL IMAGE (`_NavPill`) — widget nesting could never do tight capsule-in-capsule layouts, and raw canvas shapes had no anti-aliasing and mangled the font into a fake italic; the PIL bar gives a uniform 4px stroke gap on ALL sides, near-zero gaps between the buttons, true Inter-SemiBold + Phosphor rendering, smooth curves (3× downsampled), hover/click via hit-ranges. History: renders 40 entries per page with a "Show more" button (200 cards at once made the tab heavy to open) and gained the same top inset as the other sections; the top-right theme/gear buttons are small tight circles (28 px) instead of pills; pages no longer repeat their own section title — just a slim model·hotkey·language status line, then the options (embedded Overlay/About sections drop their inner labels too); **UI Zoom moved from General into Settings**, sitting beside Theme in a two-column Appearance row; **History gained a date filter** — a period dropdown (Today / Yesterday / Last 7 / Last 30 days) plus the search box now also matches date stamps, so typing `2026-07-14` finds a day directly.

## [0.8.7] - 2026-07-14

All 99 Whisper languages, honestly tiered.

### Added
- **Three-tier language picker** (`LANGUAGE_TIERS` in settings.py): **hand-tuned** (the original 13 — tested in Eqho, dictation-grade), **strong accuracy** (20 more — excellent published Whisper accuracy, lightly tested here: Dutch, Polish, Turkish, Hindi, Indonesian, Thai, Hebrew…), **experimental** (the remaining 66 — quality varies a lot, clearly labeled, never oversold). The dashboard dropdown shows all 99 grouped under muted section headers (the themed dropdown gained non-clickable header rows; it already scrolled).
- **English-only guard**: picking a non-English language while a distil/`.en` model is active shows a warning under the picker ("This model is English-only — pick a multilingual model in Models"), updating live when either side changes. New `is_english_only_model()` helper.
- Tray keeps the tuned 13 (99 radio items would be unusable) plus the currently active language when it's from a lower tier, and an "All 99 languages… (Dashboard)" entry.

### Changed
- README **Languages** section and the website now state the tiers explicitly — 13 tuned, 20 strong, 66 experimental — instead of "13 languages".
- **Windows release artifacts now say what they are**: `Eqho-Setup-<version>-win-x64.exe` and `Eqho-portable-<version>-win-x64.zip` (was no platform in the name — confusing next to the Linux/macOS files). Release workflow globs and the website's download matching already accept both patterns; remember the winget manifest references the installer URL on the next winget bump.

## [0.8.6] - 2026-07-14

Light-pill polish + a brand-new product website. Released together with the 0.8.3–0.8.5 overlay work (the pill era begins).

### Fixed
- **Light pill top-edge flicker** — the pill window's color-key was near-black, so anti-aliased edge pixels blended toward black; on the white pill that painted a pulsing dark fringe as the capsule breathed. The key now matches the theme (near-white in light, near-black in dark).
- **Light pill shine parity** — full-strength specular sheen in both themes (light was reduced 40%).

### Added
- **White border** on the light pill (3 px, applied post tone-map so it stays crisp).
- **Light pill translucency** — translucent but not transparent: 90% visible (window alpha; the panel stays at the user's overlay opacity). Mirrored in Eqho Mobile v0.5.3.
- **Website rebuilt as a product page** (`site/`): plain-language copy that sells the app instead of describing the repo; big responsive type; a recreated overlay (live panel + the animated listening pill) as the hero; the pill woven in for both themes (seamless-loop WebP renders from `pillfx`, 121/139 KB); a Downloads section with OS icons whose links resolve to the newest GitHub release assets via a tiny progressive-enhancement script (static fallback: the releases page); FAQ; footer. Mobile/tablet responsive throughout.
- **README "Under the hood"** — the tech specifics (engines, model host, VAD, textproc, packaging) now live in the README; the website stays non-technical on purpose.

The pill goes on-brand: blue, vibrant, and smaller.

### Changed
- **Brand-blue palette** (anchored on theme `ACCENT #58a6ff` / light `#0969da`) replaces the purple look in both themes: navy body, indigo drift, azure main ribbon, ice-cyan secondary, electric-blue caustic arc, blue rim — multiple blue shades, no purple. Dark additive gains rebalanced so the shades stay saturated and separated instead of piling into a pale haze.
- **Light theme pops now** — deeper pigment ribbons at stronger mix, frost wash cut from 0.16 → 0.06; vibrancy comparable to dark.
- **Pill resized** ~20% shorter and ~30% narrower (400×64 → 280×51), per Daniel.
- Mirrored 1:1 in Eqho Mobile v0.5.2 (AGSL shader + gradient fallback).

The pill now genuinely rides your voice.

### Fixed
- **The pill reacted barely-visibly to real dictation.** The transcriber's level signal is heavily compressed — `(rms/0.012)^0.6` pegs near 1.0 for any voiced sound — so the pill sat swollen-and-static while talking. The overlay now recovers the voice dynamics with a temporal-contrast envelope: a fast syllable follower against a slow speech baseline produces onset punches plus a sustained-voice floor — talking swings the pill through ~0.2–0.9 at roughly syllable rate, pauses let it rest (validated against synthetic speech before shipping). The transcriber itself is untouched.

### Added
- The ribbons **speed up with your voice** — animation phase is integrated per frame (`1 + 0.9×level`), so tempo rises smoothly while you speak and settles when you pause, with no visual jumps.

The dictation overlay, redesigned: the iridescent pill + the upward-filling live panel — the same look Eqho Mobile ships, now on desktop.

### Added
- **The pill** (`src/pillfx.py` + overlay rewrite) — the old dot-and-level-bar overlay is now a breathing glass capsule running an iridescent fluid animation (undulating chromatic-fringed ribbons, lower caustic arc, fresnel rim, glassy sheen — translated from the `ref/anim` orbs). The live mic level drives ribbon amplitude, fringe width and breathing. Dark theme = additive indigo glow; light theme = pigment on frosted pearl. Pure numpy → PPM → `tk.PhotoImage`, ~12 ms/frame at 25 fps, no new dependencies. On Windows the pill window is color-keyed transparent, so the capsule floats free of any plate.
- **The live panel** — partial transcription now lands in a separate rounded panel stacked toward screen center from the pill (above it for bottom anchors), **filling upward** line by line as you speak, Gemini-style. Appears with the first real words, tails long dictations (latest words win), follows theme + `overlay_font_size` + `overlay_opacity`.

### Changed
- `TranscriptionOverlay` public API unchanged (`start/show/update_text/set_level/hide/shutdown`) — `main.py` needed no changes. `overlay_position` still honored (the pill anchors; the panel stacks toward center). `overlay_show_level=False` now pins the pill's voice reactivity instead of hiding a bar (the idle animation remains).
- Mirror rule: the pill math lives in both `src/pillfx.py` (desktop) and the mobile AGSL shader (`eqho-mobile` RecordingPill) — tune them together.

## [0.8.2] - 2026-07-12

Completes and hardware-verifies the dual-engine arc — whisper.cpp/Vulkan (cross-vendor GPU, incl. AMD) now runs and is verified alongside faster-whisper, with a UI engine picker and seamless runtime switching. First release since 0.6.9, so it also carries the v0.7.x–0.8.x work (auto-format, per-app paste rules, mic sensitivity, subprocess model host). (0.9.0 is reserved for a larger milestone.)

### Added
- **CONTRIBUTING.md** — dev setup, smoke-gate requirement, architecture rules (oskit-only OS code, theme-only styling, Variable helpers), bug-report guidance incl. eqho.log thread dumps. Phase 7 is now complete except Daniel's manual QA + demo GIF.
- **winget manifests** (`packaging/winget/`, PackageIdentifier `damt.Eqho`) — submitted to microsoft/winget-pkgs as [PR #400796](https://github.com/microsoft/winget-pkgs/pull/400796); once merged, `winget install eqho` works. For future releases: bump PackageVersion + InstallerUrl + SHA256 (`sha256sum` of the release exe, uppercase) and resubmit via a fork branch (see the PR for the pattern).
- **Inference Engine picker (UI) + seamless runtime engine switching.** The General tab's Model card now has an **Inference Engine** dropdown — Auto / faster-whisper (NVIDIA·CPU) / whisper.cpp (AMD·Intel·CPU); shows "not installed" when `pywhispercpp` is absent. Switching respawns the subprocess model host on the new backend with no app restart, via new `ModelHost.set_backend()` + `VoiceTranscriber.set_engine()`, reconciled in `App._on_settings_changed` (a no-op unless `engine_backend` actually changed, so mic/model changes are unaffected).
- **whisper.cpp/Vulkan backend is now runtime-verified end-to-end** (supersedes the v0.8.1 "not yet verified" note). A Vulkan-enabled `pywhispercpp` wheel builds + imports, and dictation transcribes on Vulkan: `ggml_vulkan: Found 2 Vulkan devices` (NVIDIA RTX 3060 + **AMD Radeon**), proving the AMD-support goal. A runtime engine switch (faster-whisper → whisper.cpp) was verified transcribing through the real model host. Build notes in `TODO.md`: the old failure was Windows **MAX_PATH(260)** at the nested `vulkan-shaders-gen` link step (not compiler inheritance); a self-contained redistributable wheel is produced by `mkwheel.py` (DLLs co-located at wheel root).
- **Windows build now bundles whisper.cpp.** `packaging/windows/eqho-win.spec` collects `pywhispercpp` + all five whisper/ggml DLLs — **explicitly**, since PyInstaller's static analysis misses the runtime-`LoadLibrary`'d `ggml-vulkan.dll`/`ggml-cpu.dll`. A build was verified to place all six files in `dist\Eqho\_internal\`; the Inno installer already globs the folder, so no `installer.iss` change was needed. The wheel builder is committed at `tools/mkwheel.py`. Builds without pywhispercpp still succeed (whisper.cpp simply absent → `engine_backend` "auto" uses faster-whisper).

### Changed
- **Landing page moved into `site/`** (was scattered at the repo root with `src/pages/` inside the Python package) — Pages workflow builds `./site`; screenshot copied to `site/public/assets/` so the page's relative image path resolves; page links updated to `danielmevit/eqho`.
- Agent docs rewritten for handoff: START_HERE now reflects the v0.8.x engine arc (dual-engine, subprocess model host) with whisper.cpp/Vulkan hardware-verified; GOTCHAS gains the tkinter default-root deadlock trap, watchdog usage, single-instance port, adaptive VAD, and the web-UI-edits-on-main sync rule.

### Fixed
- **Dropdown popups now size correctly at UI zoom.** The themed dropdown's popup is a raw `tk.Toplevel` sized in real screen pixels, but its CustomTkinter contents render at the global widget scaling (1.5 at the default 150% zoom) — so at zoom the popup box was too short (the last item clipped off the bottom) and too narrow (item text truncated). This made the **whisper.cpp** engine option look like it was missing entirely. The popup now multiplies its width/height (and the off-screen check) by the widget scaling, so every item and full label shows at any zoom level. Affects all themed dropdowns (engine, model, language, etc.).

## [0.8.1] - 2026-07-12

### Added
- **whisper.cpp backend wired (dual-engine).** The model host's second backend is now real (via `pywhispercpp`): cross-vendor GPU through Vulkan (AMD/Intel/NVIDIA) or CPU — the same engine as Eqho Mobile. `engine_backend` is now **"auto"**: NVIDIA+CUDA → faster-whisper (fastest there), otherwise whisper.cpp if installed, else faster-whisper CPU. Includes Eqho→whisper.cpp model-name mapping (distil variants → closest standard model) and safe-default segment confidence (whisper.cpp exposes text only).
- The app runs unchanged without pywhispercpp installed (auto stays on faster-whisper). Activating whisper.cpp needs a Vulkan-enabled `pywhispercpp` build — see TODO/setup. **The whisper.cpp backend code itself is not yet runtime-verified** (pending the binding install); resolve/auto-detect and the faster-whisper path are verified.

## [0.8.0] - 2026-07-11

### Changed
- **Model switching is now seamless — no restart (Option B: subprocess model host).** The Whisper model runs in a CHILD process (`src/model_host.py`); switching models kills that child and spawns a fresh one, which only ever loads ONE model — the only reliable path on CUDA stacks where a second in-process model crashes natively. The main app never loads a model, so a native inference crash kills only the child (auto-respawned), never the app. Replaces the v0.7.2 restart-on-switch flow: model changes now swap in the background (~a few seconds; overlay shows "Loading model…") while the dashboard stays open.
- The transcriber no longer imports faster-whisper in the main process (only the child does), so the app starts lighter and never holds CUDA in the UI process.

### Added
- **Pluggable inference backend** behind the model host. `faster-whisper` (NVIDIA CUDA / CPU) is the default; a **`whisper.cpp` backend** is scaffolded for **AMD/Intel GPUs via Vulkan** (and the shared mobile engine / desktop Phase 8). Selectable via the `engine_backend` setting. The whisper.cpp path still needs a Vulkan-enabled build wired + packaged and can't be verified without AMD hardware — see ROADMAP.
- `multiprocessing.freeze_support()` in run.py (required so the packaged exe spawns model-host children, not whole-app copies).

### Note
- AMD GPU acceleration: the current faster-whisper/CTranslate2 engine is CUDA-only. AMD requires the whisper.cpp/Vulkan backend (scaffolded) — the next engine milestone.

## [0.7.4] - 2026-07-11

### Added
- **Mic Sensitivity slider** (General → Dictation) — scales the adaptive VAD threshold from Low (needs louder speech, for noisy rooms) to High (picks up quieter speech, for soft mics). Directly tunable if speech isn't triggering.
- **Per-App Paste Rules** (General → Dictation) — force simulated typing or clipboard paste for specific apps by executable name (e.g. `slack.exe = typing`), overriding the global default. The target app is detected by process name at injection time.

## [0.7.3] - 2026-07-11

### Changed
- **The dashboard reopens after a model-change restart** — it comes back to the tab you were on (e.g. Models), instead of leaving you at just the tray. The restart passes `--open-dashboard --tab=<name>` to the fresh process, which reopens the dashboard ~1.2s after launch. (Tray-initiated model changes still just restart to the tray, since you weren't in the dashboard.)

## [0.7.2] - 2026-07-11

### Fixed
- **Model switching is now crash-proof (Option A: restart-on-switch).** Changing the Whisper model cleanly restarts the app so the new model loads in a fresh process — the ONLY reliable path on CUDA stacks where loading a second model in-process crashes natively. A one-time dialog explains the restart, with a **"Don't show this again"** checkbox that's remembered; after that, model changes just restart silently. Tray model changes restart too (with a notification).
- **Language changes no longer reload the model** — the language is passed per-transcription, so switching it is now instant (it was needlessly triggering the fragile model reload).

### Note
- The seamless alternative (Option B — subprocess model host, no restart) remains on the backlog as a future upgrade; restart-on-switch is the reliable fix for now.

## [0.7.1] - 2026-07-11

### Fixed
- **Lost transcription during/after a model switch** — a rapid model reload could null the model at the exact moment a transcribe ran, raising `'NoneType' object has no attribute 'transcribe'` and silently dropping the text. Transcribe calls now capture the model first and skip gracefully (logged) instead of erroring. (The model loads fine; this was the reload nulling it mid-call.)

### Note
- The deeper model-SWITCH native crash (loading a 2nd CUDA model in-process — see GOTCHAS) is separate and still pending the process-isolation fix (restart-on-switch vs subprocess host).

## [0.7.0] - 2026-07-11

### Added
- **Auto-format (Tier-1 text cleanup)** — a light-touch, fully deterministic pass over the final transcript before it's typed: fixes sentence capitalization, lone "i" → "I", and mechanical spacing (no space before punctuation, collapsed runs, chunk-seam casing). It is **safe by design — it never rephrases, reorders, or invents words** (idempotent; leaves "had had", "iOS", code-like text intact). On by default; toggle in General → Dictation. Lives in `src/textproc.py` so it's shared logic that ports to a future mobile keyboard.
- **Remove filler words** (opt-in sub-toggle) — strips a conservative set ("um", "uh", "er", "erm", "hmm", …) when auto-format is on; deliberately excludes meaning-carrying words ("like", "so", "well").
- Smoke gate now asserts cleanup behavior + idempotence.

### Note
- LLM "polish" (a local model that could rewrite the transcript into cleaner prose) is intentionally NOT included — parked on the roadmap. Dictation returns exactly what you said.

## [0.6.9] - 2026-07-11

### Changed
- GitHub rename adopted everywhere: `danielmevit/eqho` (was `DanielMevit/Eqho`) — remotes, README, installer support URL, About link, agent docs.
- Tray logo assets renamed to their true size: `logo_64_dark/white.png` (were misnamed `logo_62_*`); all code references updated. Future logo exports should use the `_64` names.

## [0.6.8] - 2026-07-11

### Fixed
- **"Mic shows signal but nothing transcribes"** — the speech gate was a fixed RMS threshold (0.003) that quiet mics/voices never crossed. The VAD threshold is now **adaptive**: it tracks the ambient noise floor and triggers at 3.5× it (clamped between 0.0009 and the old 0.003), so quiet setups transcribe reliably while noisy rooms behave as before. Hallucination gating scales with the live threshold, and the periodic mic-level log line now includes the adaptive threshold + noise floor for diagnosis.

### Changed
- **Audio-level bar recalibrated** — normal speaking volume now lands around the **middle** of the overlay (curve `(rms/0.012)^0.6`); only loud speech approaches full width. Nobody should have to shout at a dictation app.

## [0.6.7] - 2026-07-10

### Fixed
- **THE model-switch freeze — root cause caught by the watchdog and eliminated.** Thread dumps showed the dashboard thread deadlocked inside `StringVar.set` → `tk.globalsetvar`: the overlay's window (created first, on its own thread) became tkinter's default root, so every dashboard Variable/font silently belonged to the overlay's interpreter — cross-thread Tcl calls that intermittently deadlocked and made the whole dashboard sluggish. The overlay now releases the default-root claim, all tab Variables bind explicitly to the dashboard's root, and the constant cross-interpreter chatter (the "heavy/laggy" feel) is gone.
- **Start chime is now reliable** — mic starts first, the blip plays to completion, THEN volume ducking mutes the output (the fire-and-forget blip raced the mute and was sometimes silent).
- **Overlay bottom-center is exact** — positions anchor to the Windows work area (excludes the taskbar) with a tighter 24 px margin.
- **Multi-line overlay text aligns left** (was centered per-line), long dictations show the **latest tail** with a leading ellipsis, and the box re-fits/repositions as lines wrap.

### Changed
- **Livelier audio-level line** — sqrt loudness curve, up to 90% of the overlay width (was 35%), faster attack/gentler release.
- **Snappier partials** — live preview updates every 1.0 s of speech (was 1.5 s).
- Window drag-resizes debounce the responsive rebuild (150 ms) instead of rebuilding mid-drag.

## [0.6.6] - 2026-07-10

### Changed
- **Branding: damt.xyz** — the Windows installer's publisher is now `damt.xyz` (was the personal name), publisher URL points to https://damt.xyz, the About tab gains a Website row, README credits "Made by damt.xyz", and the macOS bundle/LaunchAgent id is `xyz.damt.eqho`. Author credit stays in About + README license.

### Fixed
- **The model-switch freeze — root cause identified from the log.** Frozen sessions were never dying: multiple Eqho instances (installed autostart copy + dev runs + killed-but-zombie relaunches) each held a Whisper model in the 6 GB GPU, and the next CUDA load hung in Windows WDDM paging instead of erroring. Fixes:
  - **Single-instance lock** — a second Eqho now shows "already running" and exits instead of double-hooking the hotkey and stacking VRAM.
  - Model switches force garbage collection so the old model's VRAM is freed *before* the new one loads.
- **Hotkey registration hardened** — register/unregister is serialized behind a lock (background settings threads could race it into a dead state → Alt+Q stopped working), registration failures now log loudly, and settings applies are single-flight.

## [0.6.5] - 2026-07-10

### Fixed
- **Stale "active model" display** — with in-place card updates, tab headers kept showing the previous model. Headers now refresh in place on model change, and hidden tabs rebuild on next show.

### Added
- **Freeze watchdog** — the dashboard beats once a second from inside its Tk loop; if the UI stalls >5 s, every thread's stack is dumped into `eqho.log`, so a freeze pinpoints its own cause.
- **`python run.py --diagnose [model]`** — headless model-switch diagnostic: timed cache checks for all models, timed load of the current model, timed switch to the target (exact in-app reload path), with automatic thread dumps if any phase exceeds 60 s. Never saves settings.
- Model-load phase timings in the log (weights, CUDA verification).
- `is_model_cached` results memoized for 5 s (the Models tab asks 9× per build; the first faster-whisper import costs ~0.9 s).

## [0.6.4] - 2026-07-10

### Fixed
- **Downloaded distil models showed "Not downloaded"** (Select disabled) — the cache check missed the `faster-distil-whisper-*` repo naming; it now asks faster-whisper itself with `local_files_only=True`.
- Settings changes apply on a background thread for every caller (tray menu included) and eagerly preload the newly selected model with tray notifications.

### Added
- Rotating file log at the config dir (`eqho.log`) + unhandled-exception hooks for main thread and all threads — crashes in the windowed exe finally leave evidence.

## [0.6.3] - 2026-07-10

Review round 3 + first public GitHub Release.

### Fixed
- **The italic headings, actually fixed.** Root cause found: systems with many installed Inter variants (variable-font instances incl. italics) make Windows' bold-matching resolve "Inter bold" to an *italic* instance. Bold text now binds directly to the "Inter SemiBold" family — no bold matching, no italics. Applies to tab titles, section labels, card names, everything.
- **Models tab flashing** — selecting a model or starting a download no longer rebuilds the whole tab; cards update in place (border, ● marker, status, buttons).
- **Silent download failures** — a failed download now shows "Download failed — check logs" on the card and brings the ↓ button back for retry; the progress poller no longer dies when one card misbehaves.
- Model switching lag reduced (no tab rebuild; the engine reload already ran on a background thread).

### Changed
- **Tighter vertical rhythm** — title→subtitle gap halved, subtitle→content reduced ~25%, section headers pulled in; the whole UI reads denser and less chunky.
- **Smoother scrolling** — smaller canvas scroll increment (the default felt jumpy, especially at higher UI zoom).
- **Default UI zoom is 125%** (was 150%). Existing installs keep their saved zoom — change it in General → Interface.
- Dropdown text nudged 1 px down (Inter metrics sit text slightly high in boxes).

### Added
- **Overlay audio-level indicator** — a short accent line along the overlay's bottom edge that eases with your live mic level; subtle, never covers the text. Toggleable: Overlay → "Audio Level Indicator".
- README: SEO keyword footer for search discoverability.

## [0.6.2] - 2026-07-10

Second review round + public launch push (dev merged to public `main` at v0.6.1).

### Fixed
- **Dark-theme logo actually shows the dark-theme artwork now.** Root cause: `logo/new logo/` sources were already mode-named, so the v0.6.1 file swap double-flipped them. Verified by pixel luminance; `tools/make_icons.py` is now a same-name copy with the convention documented.

### Changed
- **Stacked setting rows** — every label+control pair now stacks vertically (control below, left-aligned) instead of side-by-side, so controls no longer crush into labels at narrow window widths, in any column count.
- **UI is 50% bigger by default** — dashboard renders at 150% zoom, and a new **UI Zoom** setting (General → Interface: 100–200%) rescales the whole dashboard live. Responsive breakpoints scale with zoom.

### Added
- **Model downloads in the Models tab** — non-downloaded models show a disabled Select button plus a square ↓ download button; downloading cards show a live percent readout and a thin progress bar filling left→right along the card bottom (size-based estimation). Select enables automatically when the download completes.

## [0.6.1] - 2026-07-10

Polish pass from Daniel's first installed-build review.

### Changed
- **Softer chime** — lower register (G4/B4), ~10 dB quieter, full swell envelope; nothing urgent-sounding, both start and stop.
- **Theme switching is fast now** — tabs build lazily (only the visible tab rebuilds on a theme change or first open; others build when visited).
- **Segmented controls** (Hotkey Mode, Paste Mode) — rounder corners, inset trough, and a new `accent_selected` fill tuned so the text passes AA contrast in both themes.
- **Toggle switches** — the knob is now accent-blue like the track (was a near-black circle on the blue track in light mode).
- **No italics anywhere** — all UI fonts are now created with slant explicitly forced to roman.
- **Section labels lost the "▶" icon** — plain uppercase text.
- **Logo asset naming convention flipped to theme-served**: `*_dark.png` is the file shown IN dark mode (light artwork) and `*_white.png`/`*_light.png` in light mode. Files swapped in `assets/` + `logo/`, all code references updated, `tools/make_icons.py` maps the color-named sources in `logo/new logo/` accordingly.
- **README rewritten** for the public launch — tighter, approachable, SEO-friendly (offline/private/free voice-to-text keywords, install-first structure, FAQ), with the AGPL attribution requirement stated plainly.

## [0.6.0] - 2026-07-10

Cross-platform groundwork + Linux/macOS packages. Core dictation (hotkey → record → transcribe → inject) now targets all three OSes; extras degrade gracefully.

### Added
- **`src/oskit/` platform layer** — volume ducking, window focus, autostart, bundled-font loading, theme detection, and mic-ducking policy behind one interface with windows / linux / darwin implementations (pycaw+winreg+gdi32 / wpctl-pactl+XDG+fontconfig+gsettings+xdotool / osascript+LaunchAgent+AppleInterfaceStyle). Base methods are safe no-ops, so missing capabilities degrade instead of crashing.
- **pynput hotkey backend** — `hotkey_backend: auto` setting keeps Windows on the proven `keyboard` lib and gives Linux (X11) and macOS working global hotkeys in both toggle and hold modes.
- **Linux packaging** — `packaging/linux/`: onedir spec + `build.sh` producing `Eqho-linux-<v>.tar.gz` and (when appimagetool is present) an AppImage; `.desktop` entry.
- **macOS packaging** — `packaging/macos/`: `.app` bundle spec (LSUIElement menu-bar app, mic-usage description) + `build.sh` producing an unsigned `Eqho-macos-<v>.dmg`; `assets/eqho.icns` generated by `tools/make_icons.py`.
- **CI build matrix** — release workflow now also runs ubuntu (xvfb-headless smoke gate) and macos jobs, attaching per-OS artifacts to every `v*` release.

### Changed
- `requirements.txt` platform markers: `keyboard` and `pycaw` install on Windows only.
- Windows-only code paths removed from feature modules: fonts/theme/tray/injector/main/transcriber now delegate to oskit (public interfaces unchanged); the overlay's DWM call is guarded off-Windows.
- Known limits documented in GOTCHAS: Wayland hotkeys (X11 is the Linux v1 target), macOS Accessibility/Input-Monitoring permissions, hotkey-capture UI still Windows-only.

## [0.5.0] - 2026-07-10

All Phase-5 local features — no cloud, no server, everything on-device.

### Added
- **Transcript history** — every dictation is saved to `history.jsonl` in the config dir (pruned at 1000); the History tab is now functional: newest-first list, live search, per-entry copy/delete, Clear All, export to .txt. Toggle: General → Dictation → "Save History".
- **Custom vocabulary** — a General-tab textbox whose content is passed to Whisper as `initial_prompt`, biasing recognition toward your names/jargon.
- **Text replacements** — user-defined substitutions (word-boundary, case-insensitive) applied before injection; small `spoken => written` editor dialog.
- **Voice commands** (opt-in) — whole-utterance commands: "new line", "new paragraph", "period", "comma", "question mark", "colon", …; "delete that" removes the previous utterance (or backspaces the last injected text). Punctuation and newlines join smartly (no stray spaces).
- **Sound feedback** — synthesized start/stop blips via sounddevice (no assets, cross-platform); start blip plays before volume ducking so it stays audible.
- `--smoke` now also asserts textproc command/replacement/join behavior and a history read/write/prune round-trip.

## [0.4.1] - 2026-07-10

### Added
- **Windows packaging pipeline** (`packaging/windows/`) — onedir PyInstaller spec (version parsed from `src/version.py`), `build.ps1` producing `dist\Eqho\`, `Eqho-portable-<version>.zip`, and (when Inno Setup is installed) `Eqho-Setup-<version>.exe`.
- **Inno Setup installer** — per-user (no UAC), Start Menu shortcut, optional desktop icon, "start when you sign in" checkbox that writes the same Run-key value as the in-app toggle, launch-after-install, clean uninstall that preserves settings and models.
- **GitHub Actions release workflow** — every `v*` tag builds the portable zip + installer on `windows-latest` (smoke gate first) and attaches them to the GitHub Release; `workflow_dispatch` for dry runs.

### Changed
- Root `Eqho.spec` and `build.ps1` retired in favor of `packaging/windows/`; COMMANDS.md updated.
- Verified: the packaged `Eqho.exe --smoke` passes the full headless gate (settings, 17 audio devices, model load, silence transcription).

## [0.4.0] - 2026-07-10

### Changed
- **UI overhaul (Toolcraft-inspired, original implementation)** — near-black dark theme (`#0a0a0b` canvas, `#151517` cards), hairline 1px borders on cards/inputs/dropdowns, compact radii (4/6/8/12), denser Inter type scale. Light theme keeps Eqho's light palette with the same new geometry. Accent remains Eqho blue `#58a6ff`.
- **`dashboard.py` split into `src/ui/` package** — widgets / layout / context / tabs / orchestrator (~1700-line file retired); tabs own their state and talk via a small pub-sub (`DashboardContext`); dead `settings_ui.py` removed.
- **Theme is the single styling source** — new `theme.font()` helper; zero inline font tuples or hex literals in `src/ui/`; primary/secondary/ghost button recipes.

### Fixed (the five deferred 0.3.1 issues)
- **Dropdown polish** — closed state has a hairline border and a right-pinned chevron; popup supports Up/Down/Enter/Escape and scrolls the selection into view.
- **Title-bar icon** — now set 260 ms after creation (outlasting CTkToplevel's own deferred icon call that kept overwriting it) and theme-matched (white mark on dark, blue on light).
- **Tray icon theme detection** — the taskbar theme is now re-polled every 15 s, so switching Windows theme updates the tray icon without toggling recording.
- **Responsive rebuild glitch** — each tab records the column count it was built with and rebuilds on show if stale (no more resize + re-click).
- **Column spacing** — unified padding law (card inset = 12 px everywhere, single-column and grid alike).

### Added
- **Dark title bar** via DWM (attr 20/19) matching the app theme, reapplied on theme switch.
- **Overlay animations** — pulsing accent recording dot, alpha fade in/out.
- **New logo assets adopted** — `logo/new logo/` PNGs copied into `assets/` + `logo/`, `eqho.ico` regenerated (`tools/make_icons.py`).

## [0.3.3] - 2026-07-09

### Added
- **`python run.py --smoke`** — headless self-check (settings → audio devices → tiny-model load → silence transcription) printing a JSON report; the standard verification gate for future milestones and CI.
- **Hallucination gating** — near-silent buffers are skipped (peak RMS < 1.5× VAD threshold), segments with `no_speech_prob > 0.6` and `avg_logprob < -1.0` are dropped, and short utterances matching known Whisper artifacts ("Thank you.", "Thanks for watching.", …) are discarded.
- **CPU warm-up** — a dummy inference after CPU model load removes first-phrase lag (CUDA already had a smoke test).
- **`model_dir` setting** — model cache location is configurable; resolves to the legacy `D:\EqhoModels` when present (auto-pinned on first load, nothing re-downloads) or the platform cache dir on fresh installs.

### Changed
- **Config paths via `platformdirs`** (new dependency) — same `%APPDATA%\Eqho` on Windows, correct native dirs on Linux/macOS (groundwork for Phase 6).
- **Model loading moved off the hotkey thread** — first activation no longer freezes hotkey handling; the overlay shows "Loading model…" and audio spoken during the load is queued and transcribed once ready. Also serialized behind a dedicated lock (fixes the preload-vs-hotkey double-load race).
- **Audio buffering is O(n)** — chunk list instead of repeated `np.concatenate`; live partials re-transcribe at most the last 10 s (finals still use the full buffer).
- **Default mic is now the system default** (`audio_device: null`) — the old hardcoded device 3 stays only where it's already persisted in settings.
- **Toggle-mode state authority moved to the app** — the hotkey layer only debounces, so a failed mic start no longer desyncs the toggle.
- Clipboard paste falls back to simulated typing when the clipboard is unavailable; a non-text clipboard is no longer clobbered with an empty string.
- Mic errors surface via `consume_mic_error()` instead of private attribute pokes; `_target_hwnd`/`_saved_volume`/pending text are consistently lock-guarded.

## [0.3.2] - 2026-07-09

### Added
- **CodeGraph index** — repo is now CodeGraph-indexed for structural navigation (`codegraph init`; `.codegraph/` gitignored). Markdown no longer hand-maintains file maps.
- **`src/version.py`** — single source of truth for the version; the About tab reads it (fixes the displayed "0.3.0" lagging the documented 0.3.1).

### Changed
- **Docs restructured per the `_refs` AI-setup playbook** — new root `AGENTS.md` (short router) + `docs/ai/` intent files (`START_HERE`, `DESIGN_SYSTEM`, `DECISIONS`, `GOTCHAS`). `SOUL.md` and `TODO.md` moved to repo root; `agent-instructions/` removed (its rulebook content absorbed into the router + GOTCHAS + DECISIONS). TODO de-staled (license + docs-relocation items were long done).
- **ROADMAP renumbered** for the 2026-07 overhaul: Phase 3 = engine hardening (v0.3.x), Phase 4 = UI overhaul + Windows packaging (v0.4.x), Phase 5 = local features (v0.5.x), Phase 6 = cross-platform (v0.6.x), Phase 7 = public launch (→1.0), Phase 8 = whisper.cpp native engine (future).
- README structure tree replaced with a short pointer (CodeGraph owns structure); build.ps1 header no longer hardcodes a version.

## [0.3.1] - 2026-04-01

### Added
- **Custom ThemedDropdown widget** — replaces native `tkinter.Menu` popups with a fully themed dropdown. Rounded corners via DWM API, themed colors, scroll support for long lists, click-outside-to-close.
- **Tray icon theme detection** — reads `SystemUsesLightTheme` from Windows registry to pick white icon on dark taskbar, blue icon on light taskbar.
- **Window title bar icon** — `iconphoto()` from `logo_32_dark.png` at 16/32/48px sizes, replacing legacy `.ico`.

### Changed
- **Dashboard always-on-top disabled** — dashboard no longer stays above all windows. `_focus_existing()` temporarily sets topmost to steal focus, then disables after 100ms. Overlay remains always-on-top.
- **About tab responsive** — split into `_build_about_details()` and `_build_about_credits()` with 2-column grid layout on wider windows.

### Known Issues (deferred)
- ThemedDropdown closed state renders without rounded corners and small chevron indicator.
- Title bar icon may still show old icon due to OS/customtkinter cache — may need settings cleanup.
- Tray icon theme detection not yet taking effect — needs runtime debugging.
- Responsive tab rebuild requires resize + re-click on some tabs (General, About).
- Column spacing inconsistent across tabs — needs unified padding audit.

## [0.3.0] - 2026-03-31

### Added
- **Dashboard** — full settings window with sidebar navigation (General, Overlay, Models, History, About). Built on customtkinter for modern rounded widgets.
- **Theme system** — dark, light, and system (auto-detects Windows theme) modes. Horizontal pill switcher in the dashboard sidebar ("Light / Dark / System"). Theme applies to dashboard and overlay.
- **Eqho Design System** — consistent color palette, spacing, and radius tokens. Accent: Eqho blue (#58a6ff).
- **Model cards** in Models tab — detailed info per model with download status, language scope, size, device, recommendation text. Select directly from cards.
- **Overlay tab** — dedicated settings page with enable/disable switch, position dropdown, opacity slider, font size slider.
- **History tab** (placeholder) — coming in Phase 3, shows planned features.
- **About tab** — version info, tech stack credits, author link to GitHub profile.
- **Dashboard singleton** — clicking the tray icon when the dashboard is already open focuses the existing window instead of opening a duplicate. Thread-safe with `_opening` guard.
- **Responsive dashboard layout** — resizable window with 2→3 column grid based on window width (breakpoints at 560px, 900px). Tabs rebuild on resize.
- **Tab icons** — sidebar tabs and section headers display icons for visual clarity.
- **Status info bar** — tab headers show current model, hotkey, language, and mode at a glance.
- **New logo assets** — horizontal wordmark (140x60, dark/light variants), 32px "e" mark, 62px tray icon (blue on transparent).
- **Overlay rounded corners** — Windows 11 DWM API (`DWMWA_WINDOW_CORNER_PREFERENCE`) applied to the floating overlay bar.
- **Shutdown cleanup** — `shutdown_dashboard()` called before other teardown; `tk.Variable.__del__` patched to suppress RuntimeError spam on exit.

### Changed
- Tray left-click now opens Dashboard (previously toggled listening). Dashboard is the primary settings surface.
- Tray menu restructured: "Dashboard" is the default action, all settings accessible from the dashboard.
- Overlay bar is now theme-aware — colors update based on dark/light/system setting.
- Model selection no longer freezes the dashboard — settings callbacks run in a background thread.
- Theme switching now rebuilds the entire dashboard UI (sidebar + content) to apply colors consistently.
- Light theme contrast improved — gray canvas background (`#f0f2f5`) with white cards, darker secondary/muted text, more visible borders.
- Tray icon updated to use native 62px logo (no scaling). Inactive state dims to 40% brightness.
- Dropdown menus replaced with custom ThemedDropdown widget.
- Dashboard window is now resizable with minimize/maximize buttons.
- Bottom padding added to all dashboard tabs.
- `customtkinter>=5.2.0` added as a dependency.

## [0.2.1] - 2026-03-31

### Added
- **Hotkey customization UI** — press-to-capture key binding in the dashboard.
- **Start with Windows** toggle — adds/removes Eqho from the Windows registry Run key.
- **Model download progress notification** — tray notification when a model is being downloaded for the first time, and again when ready.
- **Graceful microphone error handling** — if the selected mic is unavailable, falls back to the system default and notifies the user.
- **Overlay position preference** — choose where the transcription overlay appears: bottom-center (default), top-center, or any corner.
- **Tray tooltip** — hovering the tray icon now shows the current hotkey and language.
- **Inter font** — bundled as the standard app typeface, loaded at runtime via Windows API.

## [0.2.0] - 2026-03-31

### Changed
- **Renamed project from Ekho to Eqho.** Updated all code, docs, config paths, and build scripts.
- Default hotkey changed to **`Alt+Q`** (Q for Eqho). Single left-hand combo, no conflicts.
- Default mic set to Realtek Mic Array (device 3) to avoid Bluetooth HFP profile switching.
- Default volume duck set to **Mute** while speaking.
- Config paths: `%AppData%\Eqho`, `D:\EqhoModels`.

### Added
- **Microphone selector** in tray menu — pick which mic to use for dictation.
- **Volume While Speaking** option in tray menu — Off, 50%, 25%, 10%, or Mute. Silently controls system volume via Windows Core Audio API (pycaw).
- Emergency unmute on app exit via `atexit` — system audio is never left muted if Eqho crashes or is force-closed.
- `pycaw` dependency for silent programmatic volume control.

### Fixed
- Hold mode no longer cuts off the last word. Worker thread drains audio queue and flushes before mic closes.
- Hotkey mode switching (toggle ↔ hold) no longer crashes. Rewrote hold mode to use a single `keyboard.hook()` to avoid the library's internal hook corruption bug.
- Toggle mode no longer double-fires. Added 400ms debounce.
- Settings changes (hotkey mode, paste mode) skip unnecessary model reloads.
- Volume control uses COM per-thread initialization to work from hotkey callback threads.

## [0.1.4] - 2026-03-30

### Fixed
- Text injection now pastes into the correct window (e.g. Word, browser) instead of the PowerShell terminal. Captures the foreground window handle on activation and restores focus before pasting.
- Modifier key release before paste — explicitly releases all modifier keys before simulating Ctrl+V to prevent ghost key conflicts.

### Changed
- Increased post-dictation delay (0.15s → 0.4s) to allow modifier keys to fully release before paste injection.

## [0.1.3] - 2026-03-30

### Changed
- Default model switched from `medium` to **`distil-large-v3`** (English-optimized, ~6x faster than large-v3 with <1% accuracy loss).
- Model menu reorganized: Distil models (English-optimized) listed first, then multilingual models (Turbo, Medium, Small, Base, Tiny, Large v3).
- CUDA device picker now routes all models except `large-v3` to GPU (distil and turbo models fit easily in 6GB VRAM).
- Roadmap updated: Phase 4 is now whisper.cpp migration for native distribution (replacing Python/faster-whisper for the commercial release).

### Added
- New models available in tray menu: `distil-large-v3`, `distil-medium.en`, `distil-small.en`, `large-v3-turbo`.

## [0.1.2] - 2026-03-30

### Fixed
- CUDA inference now falls back to CPU gracefully when `cublas64_12.dll` is missing. A smoke test runs at model load time instead of failing at first transcription.
- Removed Whisper's built-in `vad_filter` from transcribe calls -- it was too aggressive and discarding valid speech. Eqho's own energy-based VAD handles speech/silence detection.
- Lowered silence threshold from 0.01 to 0.003 RMS so quieter microphones are detected properly.
- Overlay now updates on completed segments (previously only updated on partials, so short phrases showed "Listening..." forever).
- Partial transcription now triggers every 1.5s of active speech (previously used a broken even-second-only check that rarely fired).
- Silenced noisy debug logging from PIL, httpx, httpcore, and huggingface_hub.

### Added
- Mic level diagnostic logging every 10 seconds while recording (RMS, peak, threshold, speaking state).
- CUDA Toolkit 12.9 added as a prerequisite for GPU acceleration (RTX 3060 verified working).

## [0.1.1] - 2026-03-30

### Changed
- Renamed project from Echo to **Eqho**.
- Updated all documentation to reflect faster-whisper (Whisper) as the transcription engine (replacing earlier Moonshine references).
- Updated tray icon to use the project logo instead of programmatic fallback.
- Updated config paths: `%AppData%\Eqho`, `D:/EqhoModels`.

## [0.1.0] - 2026-03-29

### Added
- Initial project scaffold with full dictation pipeline.
- faster-whisper integration for real-time speech-to-text (on-device, GPU + CPU, MIT license).
- System tray app with right-click menu: start/stop listening, model selection, hotkey mode, paste mode, language selection, overlay toggle, quit.
- Global hotkey support (`Ctrl+Shift+Space` default) with toggle and hold-to-talk modes.
- Floating overlay bar at screen bottom showing live partial transcription.
- Text injection into the active window via clipboard paste or simulated keystrokes.
- Settings persistence to `%AppData%\Eqho\settings.json` across sessions.
- Audio device enumeration via sounddevice.
- Multi-language support: 13 languages.
- Model selection: Tiny, Base, Small, Medium, Large v3.
- PyInstaller packaging support (`Eqho.spec` + `build.ps1`) for standalone `.exe`.
- Energy-based VAD for speech/silence detection with configurable thresholds.
