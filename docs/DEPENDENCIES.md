# Dependency setup (implementation workspace)

Read AGENTS.md and docs/STATUS.md first. This is the canonical setup/download guide for the clean-room implementation workspace. Inspect installed tools before downloading replacements. Use official sources below; record actual installed versions and paths in private/. Do not obtain, copy, read, or configure a PS2 BIOS. Do not follow the upstream kit's emulator/BIOS/virtual-controller setup steps for this project.

## Build and run the rewrite on Windows

| Dependency | Official source | Installation and check |
| --- | --- | --- |
| Rust + Cargo, MSVC host | https://rustup.rs/ | Install the Windows x64 rustup toolchain. This workspace was verified with rustc 1.99.0. Check `rustc --version` and `cargo --version`. Keep Cargo.lock. |
| Visual Studio C++ Build Tools | https://visualstudio.microsoft.com/visual-cpp-build-tools/ | Install Desktop development with C++, including MSVC x64/x86 and a Windows SDK. The launcher uses vswhere to locate vcvars64.bat. |
| Bevy and Rust dependencies | Cargo.toml and Cargo.lock in this folder | Cargo downloads these automatically on the first online build. Bevy is pinned to 0.19.1. neopets-data uses the RustCrypto `sha2` 0.10 crate for disc fingerprints. Bevy's `bevy_audio` feature is enabled for sound output (it brings in `rodio` 0.22 and `cpal` from crates.io); the game's audio is decoded by this workspace's own code from the ISO and handed to it as PCM, so no audio format decoders are enabled. neopets-app uses `serde_json` 1.0 (already in Cargo.lock through Bevy's own dependencies) for the level editor's JSON answers and its MCP server (docs/LEVEL-AI.md). No separate Bevy editor/engine download is needed. Do not upgrade the engine merely to set up this project. |
| Git for Windows | https://git-scm.com/downloads/win | Needed for version control; not for reading the ISO. Check `git --version`. Do not publish automatically. |

Run from the workspace root:

```powershell
scripts/cargo.cmd fetch --locked
scripts/cargo.cmd test --locked
scripts/cargo.cmd build --locked -p neopets-app
```

These are online commands when caches are missing. `--offline` is only appropriate after dependencies have been cached. Rust/MSVC are system tools, not bundled binaries in this folder.

Use Set-ISO.cmd to select the user's existing USA 1.00 ISO. Do not download the game. Inspect-ISO.cmd validates it. The private ISO path from the original machine may be wrong after moving the folder.

## Build the Linux version on Windows (optional)

docs/LINUX.md says how and why. It needs two more downloads, both outside the game's code:

| Dependency | Official source | Installation and check |
| --- | --- | --- |
| Rust's Linux standard library | rustup (https://rustup.rs/) | `rustup target add x86_64-unknown-linux-gnu`. Check `rustup target list --installed`. The linker is the toolchain's own `rust-lld`. |
| Ubuntu 20.04's system libraries | An Ubuntu archive mirror (https://mirrors.edge.kernel.org/ubuntu) | `python scripts/linux_sysroot.py`: libc6, libc6-dev, libgcc-s1, libgcc-9-dev, libasound2(-dev), libudev1, libudev-dev, libwayland-client0, libwayland-dev, each checked against the archive's SHA-256 list and unpacked into private/linux-sysroot (never committed). Only linked against; none of it goes into a release. |

No Linux machine, WSL, C cross-compiler or new Rust crate is needed: the Linux build uses the same Cargo.lock.

## Already included as source

- third_party/ps2-float (0.3.0), MIT OR Apache-2.0. See docs/PROVENANCE.md.
- third_party/gilrs-core (0.6.8), MIT OR Apache-2.0: Bevy's controller library with a 1 ms wait between its reads of the controllers on Windows (upstream 8 to 10 ms), patched in by Cargo.toml's `[patch.crates-io]`. See docs/PROVENANCE.md.

Reverse-engineering tools (Python, Ghidra, Java, Emotion Engine extension, the oracle, the decomp kit) belong to the research workspace only and are documented in the research workspace. **Clean-room implementers do not install, open, or use them.**

## Explicitly not prerequisites

No PS2 BIOS, PCSX2, ViGEmBus, or virtual-controller driver is required for this workspace. No system-wide antivirus exclusions or global configuration changes are needed merely to set it up.
