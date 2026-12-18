# RUSST-LAUNCHER

**Mario & Luigi: Superstar Saga Native Recomp — GUI Launcher**

A modular, configuration-driven GUI launcher for native game recompilations, built with GPUI and Rust.

## What is this?

RUSST-LAUNCHER is a pure-Rust GUI launcher for recompiled games. It reads configuration from TOML files and presents a configuration-driven settings UI — no hardcoded game-specific UI code. Add a new recomp by dropping in a new `games/<id>.toml` file; no launcher rebuild required.

## Repository contents

```
rust-launcher/
├── crates/
│   └── launcher/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs      # Application entry point (GPUI ApplicationHandler)
│           ├── config.rs    # Game definition schema (GameDef, Asset, AssetKind, OptionKind)
│           ├── settings.rs  # Game discovery, save/load overrides
+           └── ui.rs        * GUI: game list sidebar, settings panels, launch bar
├── games/
│   └── mlss.toml           # Example: MLSS game definition
├── Cargo.toml
└── rust-toolchain.toml
```

## Game definition format

Each game is defined by a TOML file in `games/<id>.toml`:

```toml
id = "mlss"
name = "Mario & Luigi: Superstar Saga"
binary = "../../mlss-rs/target/release/mlss-player"
rom = "/path/to/mlss.gba"
description = "Native Rust recompilation of MLSS"

[[settings]]
category = "Video"

[[settings.options]]
key = "fullscreen"
label = "Fullscreen"
type = "bool"
default = false
arg = "--fullscreen"

[[settings.options]]
key = "scale"
label = "Window Scale"
type = "enum"
values = ["1x", "2x", "3x", "4x"]
default = "2x"
arg = "--scale {value}"

[[settings.options]]
key = "volume"
label = "Master Volume (%)"
type = "number"
min = 0.0
max = 100.0
step = 5.0
default = 80
arg = "--volume {value}"
```

**`type`** can be:
- `bool` — Toggle switch (ON/OFF). `--flag` passed only when enabled.
- `enum` — Cycle through values. `--flag value` passed with selected value.
- `number` — Increment/decrement counter. `--flag value` passed with current value.
- `string` / `path` — Read-only display (stored but not passed as CLI args).

## Build

Requires Rust nightly (GPUI dependency):

```bash
cd crates/launcher
cargo build --release
```

The binary will be at `target/release/recomp-launcher`.

## Running

```bash
cargo run --release
```

Or run the built binary directly:

```bash
./target/release/recomp-launcher
```

## Usage

1. **Launch the app** — Displays a list of discovered games in the sidebar.
2. **Select a game** — Click a game in the sidebar to view its settings.
3. **Adjust settings** — Toggle booleans, cycle enums, increment/decrement numbers.
4. **Launch** — Click the "Launch" button to start the game with your settings applied as CLI arguments.

Settings are automatically saved to `~/.config/recomp-launcher/overrides/<game-id>.toml` and restored on next launch.

## Architecture

```
┌─────────────┐      ┌──────────────────┐      ┌─────────────────┐
│   App       │      │   GameDef        │      │   Application   │
│  (main.rs)  │      │   (config.rs)    │      │   (renderer.rs) │
│             │      │   • id           │      │   • start()     │
│             │      │   • name         │      │   • render()    │
│             │      │   • binary       │      │                 │
│             │      │   • settings[]   │      │                 │
│             │      │   • options[]    │      └─────────────────┘
│             │      │   • validation   │
│             │      └─────────────────┘
│             │
│             ▼
│    ┌──────────────────┐      ┌─────────────────┐
│    │   Settings       │      │   Launch        │
│    │   (settings.rs)   │      │   (launch.rs)   │
│    │   • discover()   │      │   • launch()    │
│    │   • load_*()     │      │   • build_args()│
│    │   • save_*()     │      │                 │
│    └──────────────────┘      └─────────────────┘
```

## How it works

1. **Discovery**: `discover_games()` scans `games/*.toml` directories for game definitions.
2. **Defaults**: Each game's defaults are loaded from its TOML definition.
3. **Overrides**: User changes are saved to `~/.config/recomp-launcher/overrides/<game-id>.toml`.
4. **Launch**: On launch, the settings are converted to CLI arguments and passed to the game binary.
5. **Game loop**: The game runs as a separate process; the launcher waits for it to exit.

## Building from source

```bash
cd crates/launcher
cargo build --release
```

Requires Rust nightly (GPUI uses nightly-only features).

## Project structure

```
crates/launcher/
├── Cargo.toml
├── src/
│   ├── main.rs     # Application entry point
│   ├── config.rs   # Game definition schema
│   ├── settings.rs # Discovery + persistence
│   └── ui.rs       # GPUI UI (game list, settings, launch button)
```

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/your-feature`)
3. Commit your changes (`git commit -am 'Add some feature'`)
4. Push to the branch (`git push origin feature/your-feature`)
5. Open a Pull Request

## License

This project is for educational and preservation purposes. You must own a legal copy of any game ROMs you use with this launcher.

No Nintendo code, assets, or ROM images are included in this repository.