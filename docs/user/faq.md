# FAQ

**Is my audio uploaded anywhere?** No. Speech recognition runs locally via whisper.cpp on your GPU or CPU. Eqho goes
online only to download a voice model, and, only if you opt in, to send anonymous usage stats that never include audio
or text. See [Privacy](privacy.md).

**Does it cost anything?** The GitHub downloads, winget and source builds are free and open source under Apache-2.0,
with no trial, no word limits and no licensing code. The Microsoft Store version is a one-time purchase after a 15-day
free trial, with no subscription; it is signed, updates itself and supports development.

**Does it work on AMD or Intel graphics, or without a graphics card?** Yes. whisper.cpp with Vulkan accelerates
NVIDIA, AMD Radeon and Intel Arc graphics without extra downloads such as the CUDA Toolkit; Macs use Metal. On PCs
with integrated graphics or no GPU, Eqho runs multi-threaded on the CPU and recommends compact Q5 models such as Base
Q5 or Small Q5.

**How fast and accurate is it?** Whisper-class accuracy: 1.39% word error rate on LibriSpeech reference clips with
`large-v3-turbo`, transcribing a 10.4 s clip in about 0.25 s on an RTX 3060. On a multi-core CPU with `tiny` or
`base-q5`, a 10 s clip takes about 0.7 to 1.5 s. Pick smaller models for speed and larger ones for tougher audio.

**What do I need to run it?** A 64-bit system (Windows 10 1809 or later, Windows 11, Linux x64 or macOS) and 60 MB to
1.6 GB of disk space for the voice model. A graphics card helps but is not needed.

**Can I change the hotkey?** Yes. Alt+Q is the default. Pick another shortcut in the General tab and choose Toggle or
Hold-to-Talk.

**Where are my settings and history?** In your user config folder, for example `%APPDATA%\Eqho` on Windows, never in
the cloud. [Install and uninstall](install.md) lists every location.

**Linux: global hotkey and pasting on Wayland?** On GNOME Wayland, Eqho registers its hotkey through GNOME settings
and pastes through the desktop portals; X11 works directly.
