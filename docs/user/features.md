# Features

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/app-dark.webp" />
  <img src="../../assets/readme/app-light.webp" width="100%" alt="The Eqho dashboard with microphone, hotkey, language, custom vocabulary and delivery settings" />
</picture>

## How dictation works

1. Click into any app where you want text.
2. Press **Alt+Q**. The floating pill appears and listens without stealing focus.
3. Speak naturally. Hover the pill, or pin the under-pill bar open, to cancel silently (`✕`), switch language, or
   flip between Batch and Live.
4. Press **Alt+Q** again, or click `✓` on the under-pill bar. Your words land in the focused app, cleaned up and
   capitalized.

Use toggle or hold-to-talk; the hotkey can be changed in the General tab.

## Everything Eqho does

- **Dictation into any application** through a private clipboard paste (kept out of Windows Win+V history) or
  simulated Unicode typing, with per-app paste rules and focus checks.
- **Floating listening pill and under-pill bar.** The glass pill reacts to your voice. The bar shows a silent cancel,
  a live timer, a searchable language menu with recent-language chips, the Batch/Live toggle, pin and Done. The pill
  follows you across monitors, its size and opacity are adjustable, and an optional live text preview shows what is
  being heard.
- **Batch and Live delivery.** Batch commits the text when you stop; Live delivers it phrase by phrase. Set it in
  General → Behavior or on the under-pill bar.
- **Settings dashboard** with dark, light and system themes, and in-window UI zoom from 100% to 200%.
- **Guided first run**: language picker, live microphone meter, a model picker matched to your hardware with download
  speed and time, an audio ducking choice and a readiness checklist.
- **Voice models.** Full-precision Whisper models from `tiny` to `large-v3`, plus compact Q5 models: Base Q5 (60 MB),
  Small EN Q5 (190 MB), Small Q5 (190 MB) and Large v3 Turbo Q5 (574 MB). The Inference Engine picker chooses Auto,
  GPU (Vulkan) or CPU.
- **Transcript history**: searchable, filtered by date in your local time zone, exportable, stored locally, cleared in
  one click. Rows are selectable for copying.
- **Custom vocabulary, text replacements and voice commands.** Teach Eqho names and jargon, fix recurring terms
  literally (safe for things like `C++`), and optionally say "new line", "period" or "delete that".
- **Volume ducking** lowers or mutes other audio while you dictate.

See [Languages](languages.md) for language support.
