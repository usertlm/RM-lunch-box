# RM-lunch-box

A multi-purpose Minecraft launcher (HMCL-style) written in Rust with [GPUI](https://www.gpui.rs).
This repository contains only the launcher and the support crates it depends on — not the game
itself.

The game engine (Ferrite Core / RustMinecraft) lives in a separate repository
(`usertlm/RUST-MINECRAFT`); the launcher downloads and auto-installs game builds from there via
`backend::REPO`.

## Features

- **Play**: detects whether RUST-MINECRAFT is installed, downloads/updates it automatically, prepares
  resources and launches the client (or a dedicated server).
- **Mods page**: search and auto-install from **Modrinth** (the default source):
  - Shader packs (`shaderpacks/`, Iris / OptiFine packs, auto-translated)
  - Mods (Java mods are auto-adapted into RustMinecraft content mods)
  - Resource packs (`resourcepacks/`)
  - Modpacks (imported and auto-ported)
- **Auto-adaptation**: when a Java mod is installed, `rust-minecraft-port-pack` reads its jar data
  and carries it over into a RustMinecraft content mod — no per-mod recompilation needed.
- **Configurable download source**: Modrinth by default; enter a CurseForge API key in Settings to
  switch to CurseForge.
- **Language**: English, 中文 and Русский, switchable in Settings.
- Downloads are checksum-verified (SHA-512 / SHA-1), with dependency resolution, update/remove,
  project detail pages, filters and more.

## Structure

- `launcher/`: the launcher (its own workspace). Under `src/`: `main.rs` (UI), `backend.rs`
  (install/update), `browser/` (Modrinth/CurseForge sources and auto-adaptation), `cli.rs` (CLI),
  `mcp.rs` (AI/MCP).
- `crates/`: the support crates the launcher depends on (theme, core, prepare, friends, bench,
  telemetry, port-pack, mods, release-sign).

## Build and run

```sh
cargo build --release --manifest-path launcher/Cargo.toml
# or from the launcher directory
cd launcher && cargo run --release
```

See `launcher/README.md` and `docs/mod-browser.md` for details.
