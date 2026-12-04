# Build from source

Eqho is a Rust workspace in `rust/`. You need Rust 1.95 or later.

## Windows x64

```powershell
git clone https://github.com/damt-xyz/eqho.git
cd eqho
cargo build --manifest-path rust/Cargo.toml -p eqho-app --release
```

Put the 13 whisper.cpp 1.8.4 runtime DLLs (`whisper.dll`, `ggml.dll`, `ggml-base.dll`, `ggml-cpu-*.dll`,
`ggml-vulkan.dll`) next to `Eqho.exe`, or run `packaging\windows\build-rust.ps1 -DllDir <path>`.
[docs/rust/RELEASE.md](../rust/RELEASE.md) has the clean-PC DLL build flags and the Microsoft Store MSIX packaging
(`--features store`).

## Linux and macOS

Use `packaging/linux/build-rust.sh` or `packaging/macos/build-rust.sh`; the CI workflows
`.github/workflows/rust-linux.yml` and `rust-macos.yml` show the full steps.

## First run

The first run opens the 6-step setup and downloads the voice model you pick. Settings are in `settings.json` and
history in `history.jsonl` in your config folder.

More: [architecture and agent notes](../../AGENTS.md), [docs/ai/START_HERE.md](../ai/START_HERE.md),
[brand style guide](../ai/BRAND_STYLE_GUIDE.md), [Rust plan](../rust/PLAN.md) and the [changelog](../../CHANGELOG.md).
