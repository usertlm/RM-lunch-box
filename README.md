<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT">
  <img src="https://img.shields.io/badge/Rust-1.85%2B-orange.svg" alt="Rust 1.85+">
  <img src="https://img.shields.io/github/v/release/usertlm/RM-lunch-box?label=latest%20release" alt="Latest release">
  <img src="https://img.shields.io/github/languages/top/usertlm/RM-lunch-box" alt="Top language">
</p>

<h1 align="center">🍱 RM-lunch-box</h1>
<p align="center">
  <b>A multi-purpose Minecraft launcher, HMCL-style, written in Rust.</b><br>
  Built with <a href="https://www.gpui.rs">GPUI</a> — the UI framework behind Zed.
</p>

---

## ✨ Highlights

- **🎮 Play** — auto-detects whether RustMinecraft is installed and downloads/updates it, prepares resources, then launches the client or a dedicated server.
- **🧩 Mods** — search and one-click install from **Modrinth** (default):
  - Shader packs (`shaderpacks/`, Iris / OptiFine, auto-translated)
  - Mods (Java mods auto-adapted into RustMinecraft content mods)
  - Resource packs (`resourcepacks/`)
  - Modpacks (imported and auto-ported)
- **🪄 Auto-adaptation** — installing a Java mod runs `rust-minecraft-port-pack`, which reads the jar's data (blocks, items, recipes, worldgen…) and carries it over into a RustMinecraft content mod. No per-mod recompilation.
- **🌐 Configurable source** — Modrinth by default; add a CurseForge API key in Settings to unlock CurseForge.
- **🌍 Languages** — English, 中文 and Русский, switchable in Settings.
- **🔐 Verified downloads** — every file is checksum-verified (SHA-512 / SHA-1), with dependency resolution, update/remove, project pages and filters.

---

## 🎮 Game repository

The game this launcher installs and launches is **RustMinecraft** — the Minecraft: Java Edition
engine rewritten in Rust. Its source lives in its own repository:

👉 [usertlm/RUST-MINECRAFT](https://github.com/usertlm/RUST-MINECRAFT) — the Rust implementation of
Minecraft that the launcher downloads, prepares and launches.

---

## 📦 Download

Prebuilt binaries are attached to each release:

| Platform | Asset |
|---|---|
| 🪟 Windows x64 | `rust-minecraft-launcher-windows-x64.zip` |
| 🐧 Linux x86_64 | `rust-minecraft-launcher-linux-x86_64.tar.gz` |

👉 **[Latest release →](https://github.com/usertlm/RM-lunch-box/releases/latest)**

---

## 🚀 Build from source

```bash
cargo build --release --manifest-path launcher/Cargo.toml
# run it
./target/release/rust-minecraft-launcher
```

Linux needs `libasound2-dev`, `libudev-dev`, `libxkbcommon-dev` and `libxkbcommon-x11-dev`.

---

## 🗂️ Structure

```
RM-lunch-box/
├── launcher/            # the GPUI launcher (its own Cargo workspace)
│   └── src/
│       ├── main.rs      # UI
│       ├── backend.rs   # install / update
│       ├── browser/     # Modrinth / CurseForge sources + auto-adaptation
│       ├── cli.rs       # command line
│       └── mcp.rs       # AI / MCP
├── crates/              # support crates the launcher depends on
│   ├── rust-minecraft-theme
│   ├── rust-minecraft-core
│   ├── rust-minecraft-prepare
│   ├── rust-minecraft-friends
│   ├── rust-minecraft-bench
│   ├── rust-minecraft-telemetry
│   ├── rust-minecraft-port-pack
│   ├── rust-minecraft-mods
│   └── rust-minecraft-release-sign
└── docs/                # documentation
```

---

## 📂 Data locations (saves & mods)

The launcher and the game keep their files in separate folders, so installing, updating or removing
a version never touches your worlds or mods.

| What | Windows | Linux |
|---|---|---|
| Launcher (settings, versions, benchmarks) | `%APPDATA%\rust-minecraft-launcher` | `~/.local/share/rust-minecraft-launcher` |
| Game home | `%APPDATA%\rust-minecraft` | `~/.local/share/rust-minecraft` |
| Worlds (存档) | `…\rust-minecraft\saves\` | `~/.local/share/rust-minecraft/saves/` |
| Mods (模组) | `…\rust-minecraft\rust-minecraft-mods\` | `~/.local/share/rust-minecraft/rust-minecraft-mods/` |
| Resource packs | `…\rust-minecraft\resourcepacks\` | `~/.local/share/rust-minecraft/resourcepacks/` |
| Shader packs | `…\rust-minecraft\shaderpacks\` | `~/.local/share/rust-minecraft/shaderpacks/` |

- `options.txt` (game settings) lives in the game home.
- Installed mods are listed in `rust-minecraft-mods.txt` beside `options.txt`.
- Set `RUST_MINECRAFT_HOME` (game) or `RUST_MINECRAFT_LAUNCHER_HOME` (launcher) to move either folder.

---

## 📄 License

[MIT](LICENSE) © usertlm
