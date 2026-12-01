# RM-lunch-box

RustMinecraft 的多功能启动器（HMCL 风格），用 GPUI 编写。只包含启动器本体及其依赖的支撑 crate，
不包含游戏本体。

游戏本体（Ferrite Core / RustMinecraft 引擎）在另一个仓库 `usertlm/RUST-MINECRAFT`，启动器通过
`backend::REPO` 从那里下载并自动安装游戏版本。

## 功能

- **游戏（Play）**：自动检测 RUST-MINECRAFT 是否已安装，未安装则自动下载 / 更新，然后准备资源并启动。
- **Mods 页**：从 **Modrinth**（默认源）搜索并自动安装：
  - 光影（`shaderpacks/`，Iris / OptiFine 包，自动转译）
  - 模组（Java mod 自动适配为 RustMinecraft 内容 mod）
  - 资源包（`resourcepacks/`）
  - 整合包（导入并自动 port）
- **自动适配器**：安装 Java mod 时，`rust-minecraft-port-pack` 自动读取 jar 数据并搬运成 RustMinecraft 内容 mod，无需逐个重新编译。
- **可设置下载源**：默认 Modrinth；在 Settings 里填 CurseForge API key 后可切换 CurseForge。
- 下载全程校验 SHA-512 / SHA-1，带依赖解析、更新与卸载、项目详情页、过滤器等。

## 结构

- `launcher/`：启动器（独立 workspace），`src/` 下 `main.rs`（界面）、`backend.rs`（安装/更新）、
  `browser/`（Modrinth/CurseForge 源与自动适配）、`cli.rs`（命令行）、`mcp.rs`（AI/MCP）。
- `crates/`：启动器依赖的支撑 crate（theme、core、prepare、friends、bench、telemetry、port-pack、mods、release-sign）。

## 构建与运行

```sh
cargo build --release --manifest-path launcher/Cargo.toml
# 或进入 launcher 目录
cd launcher && cargo run --release
```

详见 `launcher/README.md` 与 `docs/mod-browser.md`。
