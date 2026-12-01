# Launcher commands

<!-- Generated from launcher/src/cli.rs by cli_tools::markdown(); a test fails when this file is out of date. Update it with: RUST_MINECRAFT_WRITE_DOCS=1 cargo test --manifest-path launcher/Cargo.toml the_launcher_reference -->

Every command of `rust-minecraft-launcher`, and the tool `rust-minecraft-launcher mcp` offers for it. A tool's arguments are the command's, in snake_case. A tool runs the command with `--json` and returns what it printed. The tools that change the player's things for good need `confirm: true`. The tools that send something or reach other people say "only when the player asks". The game's own tools, `game_*`, are in [rust-minecraft-ctl-commands.md](rust-minecraft-ctl-commands.md). With No AI on, `mcp` and `agent-config` are hidden and refuse; every other command stays. See [agent-control.md](agent-control.md#no-ai).

## `rust-minecraft-launcher versions`

List RustMinecraft releases, or the installed versions.

    rust-minecraft-launcher versions

- `--installed`: Only the versions installed here (no network)

MCP: `versions`.

## `rust-minecraft-launcher install`

Download and install a release (a tag such as v2026.10.13, or "latest").

    rust-minecraft-launcher install <TAG>

- `TAG`

MCP: `install`.

## `rust-minecraft-launcher remove`

Remove an installed version.

    rust-minecraft-launcher remove <TAG>

- `TAG`

MCP: `remove`, needs `confirm: true`.

## `rust-minecraft-launcher prepare`

Prepare a version's resources from your own Minecraft install.

    rust-minecraft-launcher prepare

- `--minecraft`: The game folder of the official launcher, Prism Launcher, MultiMC, the Modrinth App, ATLauncher or GDLauncher (default: the launcher's, then every launcher's default)

MCP: `prepare`.

## `rust-minecraft-launcher play`

Start the client.

    rust-minecraft-launcher play

- `--world`: Open or create this world (a folder under saves) at once
- `--creative`: Creative mode for a new world
- `--join`: Join a friend's world with its invite code
- `--arg`: An extra argument for the game, passed through as-is (repeatable), for example --in-frame

MCP: `play`, then the `game_*` tools.

## `rust-minecraft-launcher server`

Run a dedicated server here; type commands into its console.

    rust-minecraft-launcher server

- `--dir`: The server's folder (default: the one the launcher uses)
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `server`, `server_command`, `server_log`, `server_stop`.

## `rust-minecraft-launcher notes`

Show a release's patch notes (default: the newest).

    rust-minecraft-launcher notes [TAG]

- `TAG`

MCP: `notes`.

## `rust-minecraft-launcher links`

Show the Discord, sponsor and website links.

    rust-minecraft-launcher links

MCP: `links`.

## `rust-minecraft-launcher account list`

The signed-in accounts and which one plays.

    rust-minecraft-launcher account list

MCP: `account_list`.

## `rust-minecraft-launcher account sign-in`

Sign in with a Microsoft account in your browser (device code).

    rust-minecraft-launcher account sign-in

MCP: `account_sign_in`.

## `rust-minecraft-launcher account sign-out`

Sign out: the account's tokens leave the keychain.

    rust-minecraft-launcher account sign-out <WHO>

- `WHO`: Its name or UUID

MCP: `account_sign_out`, needs `confirm: true`.

## `rust-minecraft-launcher account select`

Play as this account.

    rust-minecraft-launcher account select <WHO>

- `WHO`

MCP: `account_select`.

## `rust-minecraft-launcher account offline`

Play offline, without an account.

    rust-minecraft-launcher account offline

MCP: `account_offline`.

## `rust-minecraft-launcher settings`

Show the launcher's settings, or set one (the Settings page): selected-version TAG, minecraft-dir PATH, server-dir PATH ("default" resets a folder), install-new-versions on|off, opening-animation on|off.

    rust-minecraft-launcher settings [KEY] [VALUE]

- `KEY` (selected-version, minecraft-dir, server-dir, install-new-versions, opening-animation)
- `VALUE`: The new value (with KEY)

MCP: `settings`.

## `rust-minecraft-launcher game-args`

Show or set the extra arguments the game starts with (for example --in-frame); quotes group a word with spaces in it.

    rust-minecraft-launcher game-args [ARGS]

- `ARGS`: Omit to show the current arguments

MCP: `game_args`.

## `rust-minecraft-launcher logs`

Print the end of the game's log (logs/latest.log in the game folder), or its newest crash report.

    rust-minecraft-launcher logs

- `--lines`: How many lines of latest.log
- `--crash`: The newest crash report instead

MCP: `logs`.

## `rust-minecraft-launcher update`

Look for a newer RustMinecraft release and launcher, and install them.

    rust-minecraft-launcher update

- `--check`: Only report what is available

MCP: `update`.

## `rust-minecraft-launcher desktop-entry`

Linux: put RustMinecraft in the applications menu (an entry and the icon, under $XDG_DATA_HOME), or take it out with --remove.

    rust-minecraft-launcher desktop-entry

- `--remove`: Remove the entry and the icon, and stop adding them back

MCP: `desktop_entry`.

## `rust-minecraft-launcher data status`

What is allowed, the install ID and how many items wait (the default).

    rust-minecraft-launcher data status

MCP: `data_status`.

## `rust-minecraft-launcher data allow`

Turn kinds on: performance, crashes, bugs, benchmarks, or all.

    rust-minecraft-launcher data allow <KINDS>...

- `KINDS`

MCP: `data_allow`, only when the player asks.

## `rust-minecraft-launcher data deny`

Turn kinds off: performance, crashes, bugs, benchmarks, or all.

    rust-minecraft-launcher data deny <KINDS>...

- `KINDS`

MCP: `data_deny`.

## `rust-minecraft-launcher data show`

Print exactly what would be sent.

    rust-minecraft-launcher data show

MCP: `data_show`.

## `rust-minecraft-launcher data delete`

Delete everything sent from here, and what waits, and take a new install ID.

    rust-minecraft-launcher data delete

MCP: `data_delete`, needs `confirm: true`.

## `rust-minecraft-launcher data send`

Send what is waiting now.

    rust-minecraft-launcher data send

MCP: `data_send`, only when the player asks.

## `rust-minecraft-launcher data bug`

Send a bug report you write; it is printed first, as it would leave.

    rust-minecraft-launcher data bug <TEXT>

- `TEXT`
- `--log`: Add the end of the game's log (scrubbed, without chat)
- `--yes`: Send without asking

MCP: `data_bug`, only when the player asks.

## `rust-minecraft-launcher data benchmark`

Upload a benchmark report (docs/benchmark-report.md); it is printed first.

    rust-minecraft-launcher data benchmark <FILE>

- `FILE`
- `--yes`

MCP: `data_benchmark`, only when the player asks.

## `rust-minecraft-launcher modpack list`

The imported packs and their coverage (the default).

    rust-minecraft-launcher modpack list

MCP: `modpack_list`.

## `rust-minecraft-launcher modpack import`

Import a .mrpack, a CurseForge zip or an instance folder, and write its coverage report.

    rust-minecraft-launcher modpack import <PATH>

- `PATH`

MCP: `modpack_import`.

## `rust-minecraft-launcher modpack port`

Get the jars of what this computer can port and carry them over.

    rust-minecraft-launcher modpack port <PACK>

- `PACK`: The pack's folder name, as list shows it
- `--from`: A folder with your own jars (an installed instance, a downloads folder)

MCP: `modpack_port`.

## `rust-minecraft-launcher modpack play`

Play a ported pack as its own profile.

    rust-minecraft-launcher modpack play <PACK>

- `PACK`

MCP: `modpack_play`.

## `rust-minecraft-launcher modpack remove`

Remove an imported pack: its jars, ports and the profile's saves.

    rust-minecraft-launcher modpack remove <PACK>

- `PACK`

MCP: `modpack_remove`, needs `confirm: true`.

## `rust-minecraft-launcher mods list`

What the browser installed (the default).

    rust-minecraft-launcher mods list

MCP: `mods_list`.

## `rust-minecraft-launcher mods search`

Search for packs RustMinecraft loads.

    rust-minecraft-launcher mods search [TEXT]...

- `TEXT`
- `--kind` (mod, resource, shader, modpack)
- `--everything`: Also what was made for other versions or runs only partly, each marked
- `--source` (modrinth, curseforge)

MCP: `mods_search`.

## `rust-minecraft-launcher mods check`

Say how well a Java mod runs in RustMinecraft: its jar is downloaded (checksum checked), carried over and read; the answer is kept.

    rust-minecraft-launcher mods check <PROJECT>

- `PROJECT`
- `--everything`: Allow a version made for another Minecraft version (1.21 and later)
- `--source` (modrinth, curseforge)

MCP: `mods_check`.

## `rust-minecraft-launcher mods install`

Install a pack and what it needs, by its id or slug (checksums checked); a Java mod is ported into rust-minecraft-mods and turned on; a modpack is imported.

    rust-minecraft-launcher mods install <PROJECT>

- `PROJECT`
- `--everything`: Allow a version made for another Minecraft version
- `--source` (modrinth, curseforge)

MCP: `mods_install`.

## `rust-minecraft-launcher mods update`

Update what the browser installed (or one pack).

    rust-minecraft-launcher mods update [PROJECT]

- `PROJECT`
- `--check`: Only say what is newer

MCP: `mods_update`.

## `rust-minecraft-launcher mods remove`

Remove a pack the browser installed.

    rust-minecraft-launcher mods remove <PROJECT>

- `PROJECT`

MCP: `mods_remove`, needs `confirm: true`.

## `rust-minecraft-launcher servers list`

The servers, their folder and whether they run.

    rust-minecraft-launcher servers list

MCP: `servers_list`.

## `rust-minecraft-launcher servers create`

Create a server; with no options it is a new world, survival, normal, 10 players, friends only.

    rust-minecraft-launcher servers create

- `--name`
- `--seed`: The new world's seed (default: random)
- `--copy-world`: Start from a copy of this world folder (one of your saves)
- `--mode` (survival, creative, adventure, spectator)
- `--difficulty` (peaceful, easy, normal, hard)
- `--max-players`
- `--open`: Let anyone in (no whitelist)
- `--check-accounts`: Check players' Minecraft accounts (they must sign in with Microsoft)
- `--player`: Who may join (repeatable); the first becomes an operator
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `servers_create`, only when the player asks.

## `rust-minecraft-launcher servers set-up`

Copy an installed, prepared version's programs and game files for the servers (again).

    rust-minecraft-launcher servers set-up

MCP: `servers_set_up`.

## `rust-minecraft-launcher servers run`

Run a rust-minecraft-server command on a server, for example: servers run "My server" -- status.

    rust-minecraft-launcher servers run <SERVER> -- <ARGS>...

- `SERVER`: The server's name or folder
- `ARGS`

MCP: `servers_run`.

## `rust-minecraft-launcher servers forget`

Take a server off the list (its folder stays).

    rust-minecraft-launcher servers forget <SERVER>

- `SERVER`

MCP: `servers_forget`, needs `confirm: true`.

## `rust-minecraft-launcher mcp`

Serve the Model Context Protocol on stdin and stdout, for AI agents (refused while No AI is on).

    rust-minecraft-launcher mcp

MCP: none: this command is the MCP server.

## `rust-minecraft-launcher agent-config`

How to connect an AI agent (Claude Code, Codex, Cursor, any MCP client) to `mcp`: the config to paste and the command that adds it (refused while No AI is on).

    rust-minecraft-launcher agent-config

- `--client` (claude-code, codex, cursor, generic): Only this client
- `--test`: Start the MCP server as a client would and say whether it answered

MCP: none: it prints how to connect a client to `mcp`.

## `rust-minecraft-launcher no-ai`

Show or set No AI: on hides and turns off every AI feature (the companion, agent control, rust-minecraft-ctl and both MCP servers); off, the default, makes them available.

    rust-minecraft-launcher no-ai [STATE]

- `STATE` (on, off): Omit to show the current state

MCP: none: the player's switch.

## `rust-minecraft-launcher benchmark`

Measure the launcher: starts (the first is the cold one), page switching, idle CPU and memory, the release list fetch; writes a benchmark report to benchmarks/ in its data folder.

    rust-minecraft-launcher benchmark

- `--repeats`: How many times to start it

MCP: `benchmark`.
