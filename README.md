<div align="center">

```
╔═══════════════════════════════════════════╗
║                                           ║
║   █▀▄▀█ █▀▀ ▀█▀ █▀█ █▀█ █▀█ █▀▀ █▀▀ █   █ ║
║   █ ▀ █ ██▄  █  █▄█ █▀▀ █▄█ ██▄ █▄▄ █▄▄ █ ║
║                                           ║
║   SCORE: 120                  BEST: 450   ║
║   ┌─────────────────────────────────────┐ ║
║   │      █████                          │ ║
║   │          █        ●                 │ ║
║   │          █                          │ ║
║   └─────────────────────────────────────┘ ║
║                                           ║
╚═══════════════════════════════════════════╝
```

# METOPOECLI

### The Classic Never Dies.

The Nokia 3310 Snake, rebuilt as a fast, lightweight terminal arcade game in Rust.
Green LCD nostalgia, zero dependencies to install.

<br>

![Rust](https://img.shields.io/badge/Rust-2021-000000?style=for-the-badge&logo=rust&logoColor=white)
![Ratatui](https://img.shields.io/badge/Ratatui-0.29-9bbc0f?style=for-the-badge&labelColor=0f380f)
![Crossterm](https://img.shields.io/badge/Crossterm-0.28-9bbc0f?style=for-the-badge&labelColor=0f380f)
![License](https://img.shields.io/badge/License-MIT-9bbc0f?style=for-the-badge&labelColor=0f380f)

![Windows](https://img.shields.io/badge/Windows-supported-0078D6?style=flat-square&logo=windows&logoColor=white)
![Linux](https://img.shields.io/badge/Ubuntu%20%2F%20Linux-supported-E95420?style=flat-square&logo=ubuntu&logoColor=white)
[![Release](https://img.shields.io/github/v/release/VijaySathappan79/MetopoeCLI?style=flat-square&color=9bbc0f&labelColor=0f380f)](https://github.com/VijaySathappan79/MetopoeCLI/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/VijaySathappan79/MetopoeCLI/release.yml?style=flat-square&labelColor=0f380f&label=build)](https://github.com/VijaySathappan79/MetopoeCLI/actions)

[Install](#installation) · [Controls](#controls) · [Features](#features) · [Contributing](#contributing) · [Roadmap](#roadmap)

</div>

---

## Table of Contents

- [Game Preview](#game-preview)
- [Features](#features)
- [Installation](#installation)
- [Controls](#controls)
- [Save Data](#save-data)
- [Technology Stack](#technology-stack)
- [Project Structure](#project-structure)
- [Contributing](#contributing)
- [Roadmap](#roadmap)
- [License](#license)
- [Acknowledgements](#acknowledgements)

---

## Game Preview

<div align="center">

![10 seconds of gameplay](media/gameplay.gif)

[Watch the MP4](media/gameplay.mp4) · [Browse all screenshots](media/screenshots/)

</div>

| Main Menu | Gameplay |
|:---:|:---:|
| ![Main menu](media/screenshots/02-menu.png) | ![Gameplay](media/screenshots/03-gameplay.png) |

The [`media/screenshots/`](media/screenshots/) folder also contains the boot screen, pause, scores, settings and help screens.

---

## Features

| Feature | Description |
|---|---|
| **Classic Mode** | Original Nokia Snake gameplay: continuous movement, growing body, walls and self-collision |
| **Difficulty Levels** | Easy, Normal and Hard. Speed ramps up as you eat |
| **High Score** | Personal best saved per difficulty |
| **Leaderboard** | Local top 10 scores with dates |
| **Retro Themes** | Nokia green LCD monochrome theme, plus black-and-white |
| **Pause / Restart** | Pause and resume, or restart instantly |
| **Game Over Screen** | Final score, new-best star and replay option |
| **Retro Sound** | Optional terminal-bell sound effects |
| **Terminal Resize** | Adapts to smaller terminals with a compact layout |
| **Cross-Platform** | Windows and Linux (plus macOS from source) |

No power-ups, no enemies, no unnecessary mechanics. Just nostalgia.

---

## Installation

### One-command install

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.ps1 | iex
```

**Ubuntu / Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.sh | bash
```

Then start playing:

```bash
snake3310
```

No Rust, Python, Node.js or other dependencies required.

### Build from source

Requires [Rust](https://rustup.rs) (stable, 2021 edition).

```bash
git clone https://github.com/VijaySathappan79/MetopoeCLI.git
cd MetopoeCLI
cargo run --release
```

To build the binary only:

```bash
cargo build --release
```

The executable is created in `target/release/`.

> Tip: use a terminal with Unicode support and at least a basic color palette for the best LCD look.

---

## Controls

| Key | Action |
|:---|:---|
| `↑` `↓` `←` `→` / `W` `A` `S` `D` | Move |
| `P` / `Esc` | Pause or resume |
| `R` | Restart |
| `Q` | Quit to menu / quit app |
| `Enter` | Start, retry or resume |
| `T` | Toggle LCD theme (menu) |
| `M` | Toggle retro sound (terminal bell) |
| `L` | High scores |

---

## Save Data

High scores, settings and the local leaderboard are stored as JSON:

| OS | Location |
|:---|:---|
| Windows | `%APPDATA%\snake3310\scores.json` |
| macOS | `~/Library/Application Support/snake3310/scores.json` |
| Linux | `~/.local/share/snake3310/scores.json` |

Override the location with the `SNAKE3310_DATA_DIR` environment variable.

---

## Technology Stack

| Component | Technology |
|:---|:---|
| Language | Rust 2021 |
| Terminal rendering | [Ratatui](https://ratatui.rs) 0.29 |
| Keyboard input | [Crossterm](https://github.com/crossterm-rs/crossterm) 0.28 |
| Randomness | [Rand](https://crates.io/crates/rand) 0.8 |
| Serialization | [Serde](https://serde.rs) + serde_json |
| Build | Cargo |
| Distribution | GitHub Releases |

Releases ship as standalone executables for Windows and Ubuntu, so players need nothing installed.

---

## Project Structure

```
MetopoeCLI/
├── src/
│   ├── main.rs        # App lifecycle, screens, input loop
│   ├── game.rs        # Snake engine, difficulty, speed ramping
│   ├── snake.rs       # Snake body, turn buffering, growth
│   ├── food.rs        # Pellet spawning on free cells
│   ├── input.rs       # Key-to-action mapping
│   ├── collision.rs   # Wall and self-collision
│   ├── score.rs       # JSON persistence, high scores, leaderboard
│   └── ui.rs          # Ratatui rendering, themes, boot animation
├── media/
│   ├── gameplay.mp4   # 10-second gameplay video
│   ├── gameplay.gif   # Animated version for embedding
│   └── screenshots/   # Boot, menu, gameplay, pause, scores, settings, help
├── install.ps1        # Windows one-command installer
├── install.sh         # Linux one-command installer
├── .github/
│   └── workflows/
│       └── release.yml  # Cross-platform GitHub Releases
├── Cargo.toml
├── Cargo.lock
├── README.md
└── LICENSE
```

<details>
<summary><b>Module overview</b></summary>

<br>

- **`game.rs`** drives the tick loop, difficulty settings and speed ramping.
- **`snake.rs`** handles the body, buffered turns (so quick key presses aren't lost) and growth.
- **`food.rs`** spawns pellets only on free cells.
- **`collision.rs`** detects wall and self hits.
- **`score.rs`** loads and saves JSON, high scores and the leaderboard.
- **`ui.rs`** renders everything with Ratatui, including themes and the boot animation.
- **`input.rs`** maps raw key events to game actions.

</details>

---

## Contributing

Contributions are welcome.

1. **Fork** the repository using the Fork button on GitHub.
2. **Clone** your fork:
   ```bash
   git clone https://github.com/<your-username>/MetopoeCLI.git
   cd MetopoeCLI
   ```
3. **Create a branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```
4. **Make your changes**, then check them:
   ```bash
   cargo fmt
   cargo clippy
   cargo run --release
   ```
5. **Commit and push**:
   ```bash
   git commit -m "Add: short description of your change"
   git push origin feature/your-feature-name
   ```
6. **Open a Pull Request** against `main` and describe what changed and why.

### Reporting bugs

Please [open an issue](https://github.com/VijaySathappan79/MetopoeCLI/issues) and include:

- Your operating system and terminal emulator
- Terminal size (columns x rows)
- Steps to reproduce the problem
- Expected vs. actual behavior
- A screenshot, if it helps

Keep changes focused and in the spirit of the project: classic Snake, nothing more.

---

## Roadmap

**Implemented**

- [x] Classic Snake gameplay with walls and self-collision
- [x] Easy, Normal and Hard difficulty with speed ramping
- [x] Per-difficulty high scores and a local top 10 leaderboard
- [x] Nokia green LCD and black-and-white themes
- [x] Pause, resume and restart
- [x] Game over screen with new-best indicator
- [x] Optional terminal-bell sound
- [x] Compact layout for small terminals
- [x] One-command installers and GitHub Releases for Windows and Linux

**Planned** (not yet implemented)

- [ ] Prebuilt macOS release and installer
- [ ] Additional retro color themes
- [ ] Automated tests for the game engine

**Future ideas**

- [ ] Optional Nokia-style maze levels
- [ ] Gamepad support

---

## License

Released under the **MIT License**. See [LICENSE](LICENSE) for details.

---

## Acknowledgements

- Inspired by *Snake* on the Nokia 3310, originally created for Nokia phones by Taneli Armanto.
- Built with [Ratatui](https://ratatui.rs) and [Crossterm](https://github.com/crossterm-rs/crossterm).

MetopoeCLI is an independent fan project. It is **not affiliated with, endorsed by, or sponsored by Nokia** or HMD Global. Nokia and 3310 are trademarks of their respective owners.

<div align="center">

<br>

**The Classic Never Dies.**

If you enjoy the game, consider giving the repo a star.

</div>