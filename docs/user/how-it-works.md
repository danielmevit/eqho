# How it works under the hood

For the technically curious; the [website](https://eqho.damt.xyz/) stays non-technical on purpose.

- **Native Rust workspace (`rust/`).** Rust 1.95 (edition 2024) with Slint 1.19 using its software renderer: no idle
  GPU context, about 3.4 MB of private memory in the tray and about 38 ms from launch to tray. On Windows the binaries
  are linked with `+crt-static`, so `Eqho.exe` and all 13 bundled DLLs import no `VCRUNTIME140`, `MSVCP140`,
  `vcomp140` or `ucrtbase`.
- **Out-of-process model host (`Eqho.exe --model-host`).** [whisper.cpp 1.8.4](https://github.com/ggml-org/whisper.cpp)
  runs in an isolated child process over IPC, so switching engine or model releases VRAM cleanly and driver faults
  never take down the tray or UI.
- **Vulkan and multi-threaded CPU.** Windows builds compile whisper.cpp with
  `-DCMAKE_POLICY_DEFAULT_CMP0091=NEW -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded -DGGML_VULKAN=ON -DGGML_OPENMP=OFF -DGGML_CPU_ALL_VARIANTS=ON -DGGML_BACKEND_DL=ON`
  and load the CPU and Vulkan backends that match the machine through `ggml_backend_load_all_from_path`. Linux uses
  Vulkan plus dynamic CPU backends; macOS uses Metal and Accelerate. Confidence gating uses
  `whisper_full_get_segment_no_speech_prob` and token log-probabilities.
- **Audio and voice activity detection (`eqho-platform-*`, `eqho-core`).** Capture at 16 kHz mono (WASAPI on Windows,
  supporting 16/24/32-bit integer and 32-bit float PCM; PipeWire/PulseAudio on Linux; CoreAudio on macOS), with a
  self-calibrating adaptive VAD and a bounded pre-roll buffer.
- **Deterministic text pipeline (`eqho-core/src/textproc.rs`).** Language-aware casing and spacing cleanup, opt-in
  voice commands and literal user replacements. It never rephrases your words; no LLM touches your transcript.
- **Overlay (`eqho-overlay`).** On Windows, per-pixel alpha layered windows (`UpdateLayeredWindow` with
  `WS_EX_NOACTIVATE` / `MA_NOACTIVATE`) draw the pill, the under-pill bar, the language menu and the live preview
  without stealing focus. Linux and macOS have native non-activating equivalents.
- **Packaging.** Inno Setup 6 installer (about 14 MB), portable zip (about 29 MB), winget, and a Microsoft Store MSIX
  pipeline (`packaging/windows/AppxManifest.xml`, `build_msix.ps1`, `generate_assets.py`, compile-time
  `EQHO_STORE_ID`). Linux and macOS packages are built by `packaging/linux/build-rust.sh` and
  `packaging/macos/build-rust.sh`.
- **Analytics.** Off by default (`analytics_enabled: false`) and inert in source builds without a build-time key. See
  [Privacy](privacy.md).
