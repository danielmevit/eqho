<p align="center">
  <a href="https://eqho.damt.xyz/">
    <img src="assets/logo_64_dark.png" width="80" height="80" alt="Eqho app icon" />
  </a>
</p>

<h1 align="center">Eqho</h1>

<p align="center">Free, offline voice-to-text dictation for Windows, Linux and macOS.</p>

<p align="center">
  <a href="https://apps.microsoft.com/search/publisher?name=damt.xyz&hl=en-US"><strong>Microsoft Store</strong></a> ·
  <a href="https://github.com/damt-xyz/eqho/releases/latest">Download</a> ·
  <a href="https://eqho.damt.xyz/">Website</a> ·
  <a href="docs/README.md">Docs</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.webp" />
    <img src="assets/readme/hero-light.webp" width="100%" alt="Eqho typing dictated words into a notes window while the listening pill moves with the voice" />
  </picture>
</p>

Press Alt+Q in any app, talk, and your words appear where your cursor is. Speech recognition runs on your own
graphics card or processor with Whisper models through whisper.cpp, so your voice never leaves your computer. There is
no account, no cloud service and no word limit.

## What you get

- **Dictation into any app.** Word, your browser, chat, a code editor: if you can type there, you can speak there.
  Text is pasted through a private clipboard that stays out of Windows clipboard history, or typed out.
- **A pill that never steals focus.** The floating listening pill moves with your voice. Hover it to cancel quietly,
  switch language or change the delivery mode.
- **Batch or Live.** Batch pastes the whole thought when you stop. Live types it phrase by phrase while you talk.
- **Fast on any PC.** Vulkan acceleration on NVIDIA, AMD and Intel graphics cards, Metal on Macs, and multi-threaded
  CPU inference with compact models from 60 MB. About 3.4 MB of memory while it waits in the tray.
- **99 languages, labeled honestly.** 13 tuned for dictation, 20 strong and 66 experimental, switchable mid-dictation.
- **Your words, your way.** Custom vocabulary, literal text replacements and optional voice commands such as "new
  line", "period" and "delete that".
- **Nothing gets lost.** A searchable local history keeps every dictation, ready to copy if there was nowhere to paste.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/app-dark.webp" />
    <img src="assets/readme/app-light.webp" width="100%" alt="The Eqho dashboard with microphone, hotkey, language, custom vocabulary and delivery settings" />
  </picture>
</p>

## Install

- **[Microsoft Store](https://apps.microsoft.com/search/publisher?name=damt.xyz&hl=en-US) (Windows 10 and 11):** signed,
  updates itself, and supports development. It is a one-time purchase after a 15-day free trial, with no subscription.
- **[GitHub release](https://github.com/damt-xyz/eqho/releases/latest):** free and open source under Apache-2.0.

| Platform | Download |
| --- | --- |
| Windows 10/11, 64-bit | `Eqho-Setup-0.9.5-win-x64.exe` (installer) or `Eqho-portable-0.9.5-win-x64.zip` |
| Linux x64 | `.AppImage`, `.deb` (Ubuntu, Debian, Mint) or `.tar.gz` |
| macOS | `.dmg` for Apple Silicon (`arm64`) or Intel (`x64`) |

On first run a short setup tests your microphone and downloads the voice model you pick; after that Eqho works
offline. [Install and uninstall](docs/user/install.md) covers each platform, where your data lives and updates.

## Privacy

Your audio and your text are never uploaded. Eqho goes online only to download a voice model you choose and, if you
opt in, to send anonymous usage stats (never audio or text). [Privacy](docs/user/privacy.md) has the details.

## Documentation

- [Install and uninstall](docs/user/install.md)
- [Features](docs/user/features.md)
- [Languages](docs/user/languages.md)
- [How it works under the hood](docs/user/how-it-works.md)
- [Privacy](docs/user/privacy.md)
- [FAQ](docs/user/faq.md)

[All docs](docs/README.md) has the full list, including building from source.

## Contributing

- Issues and pull requests are welcome; keep one feature or fix per pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).
- Use conventional commits and add a `CHANGELOG.md` entry for anything user-visible.
- [Build from source](docs/development/build-from-source.md) has the steps; project conventions are in
  [AGENTS.md](AGENTS.md).

## Development & AI disclosure

Eqho is designed, directed, tested on real hardware, and maintained by [damt.xyz](https://damt.xyz) with extensive use of generative AI tools from start to finish — including application code, tests, documentation, packaging and CI automation, the website, store listing and marketing materials, and ongoing maintenance. Throughout, a real person steers the work and decides what is released.

This applies only to how Eqho is built and marketed. At **runtime**, Eqho does not connect to any cloud AI or generative LLM: speech recognition runs strictly locally via `whisper.cpp` on your own GPU or CPU, and text cleanup is 100% deterministic.

## License

Licensed under the [Apache License, Version 2.0](LICENSE); see [NOTICE](NOTICE). Third-party components shipped with the compiled
binaries, including whisper.cpp, Slint and Phosphor Icons, keep their own licenses; see
[THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt). Provided "as is", without warranty of any kind.

Copyright © 2026 [damt.xyz](https://damt.xyz) and contributors. The license covers the code. It doesn't cover the Eqho and damt.xyz
names and logos (Apache-2.0, section 6), so forks should use their own.
