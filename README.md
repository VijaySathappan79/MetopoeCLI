<div align="center">

<img src="assets/banner.svg" alt="METOPOECLI - The Classic Never Dies." width="100%">

<br>

**The Nokia 3310 Snake, rebuilt as a fast, lightweight terminal arcade game in Rust.**
Green LCD nostalgia. One command to install. Nothing else required.

<br>

![Rust](https://img.shields.io/badge/RUST-2021-9bbc0f?style=for-the-badge&logo=rust&logoColor=9bbc0f&labelColor=0f380f)
![Ratatui](https://img.shields.io/badge/RATATUI-0.29-9bbc0f?style=for-the-badge&labelColor=0f380f)
![Crossterm](https://img.shields.io/badge/CROSSTERM-0.28-9bbc0f?style=for-the-badge&labelColor=0f380f)
![License](https://img.shields.io/badge/LICENSE-MIT-9bbc0f?style=for-the-badge&labelColor=0f380f)

![Windows](https://img.shields.io/badge/Windows-supported-0f380f?style=flat-square&logo=windows&logoColor=9bbc0f&labelColor=0f380f)
![Linux](https://img.shields.io/badge/Ubuntu%20%2F%20Linux-supported-0f380f?style=flat-square&logo=ubuntu&logoColor=9bbc0f&labelColor=0f380f)
[![Release](https://img.shields.io/github/v/release/VijaySathappan79/MetopoeCLI?style=flat-square&color=9bbc0f&labelColor=0f380f)](https://github.com/VijaySathappan79/MetopoeCLI/releases)
[![Stars](https://img.shields.io/github/stars/VijaySathappan79/MetopoeCLI?style=flat-square&color=9bbc0f&labelColor=0f380f)](https://github.com/VijaySathappan79/MetopoeCLI/stargazers)
[![Issues](https://img.shields.io/github/issues/VijaySathappan79/MetopoeCLI?style=flat-square&color=9bbc0f&labelColor=0f380f)](https://github.com/VijaySathappan79/MetopoeCLI/issues)

<br>

[**Install**](#installation) &nbsp;·&nbsp; [**Preview**](#game-preview) &nbsp;·&nbsp; [**Controls**](#controls) &nbsp;·&nbsp; [**Features**](#features) &nbsp;·&nbsp; [**Contribute**](#contributing) &nbsp;·&nbsp; [**Roadmap**](#roadmap)

</div>

<img src="assets/divider.svg" alt="" width="100%">

## Quick Start

```bash
# Linux
curl -fsSL https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.sh | bash

# then
metopoe
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.ps1 | iex
```

No Rust, Python, Node.js or other dependencies required.

---

## Table of Contents

<details open>
<summary><b>Jump to a section</b></summary>

<br>

1. [Game Preview](#game-preview)
2. [Features](#features)
3. [Installation](#installation)
4. [Controls](#controls)
5. [Difficulty](#difficulty)
6. [Save Data](#save-data)
7. [Technology Stack](#technology-stack)
8. [Project Structure](#project-structure)
9. [Contributing](#contributing)
10. [Roadmap](#roadmap)
11. [License](#license)
12. [Acknowledgements](#acknowledgements)

</details>

<img src="assets/divider.svg" alt="" width="100%">

## Game Preview

<div align="center">

<img src="media/gameplay.gif" alt="10 seconds of MetopoeCLI gameplay" width="85%">

[Watch the MP4](media/gameplay.mp4) &nbsp;·&nbsp; [Browse all screenshots](media/screenshots/)

</div>

<br>

<table>
  <tr>
    <th align="center" width="50%">MAIN MENU</th>
    <th align="center" width="50%">GAMEPLAY</th>
  </tr>
  <tr>
    <td align="center"><img src="media/screenshots/02-menu.png" alt="Main menu"></td>
    <td align="center"><img src="media/screenshots/03-gameplay.png" alt="Gameplay"></td>
  </tr>
</table>

The [`media/screenshots/`](media/screenshots/) folder also holds the boot, pause, scores, settings and help screens.

<img src="assets/divider.svg" alt="" width="100%">

## Features

<table>
  <tr>
    <td width="50%" valign="top">

**CLASSIC MODE**
Original Nokia Snake gameplay: continuous movement, growing body, walls and self-collision.

</td>
    <td width="50%" valign="top">

**DIFFICULTY LEVELS**
Easy, Normal and Hard. Speed ramps up as you eat.

</td>
  </tr>
  <tr>
    <td valign="top">

**HIGH SCORES**
Personal best saved per difficulty, plus a local top 10 leaderboard with dates.

</td>
    <td valign="top">

**RETRO THEMES**
Nokia green LCD monochrome, plus black-and-white. Toggle with <kbd>T</kbd>.

</td>
  </tr>
  <tr>
    <td valign="top">

**PAUSE / RESTART**
Pause and resume at any time, or restart instantly.

</td>
    <td valign="top">

**GAME OVER SCREEN**
Final score, new-best star and a replay option.

</td>
  </tr>
  <tr>
    <td valign="top">

**RETRO SOUND**
Optional terminal-bell sound effects. Toggle with <kbd>M</kbd>.

</td>
    <td valign="top">

**RESPONSIVE TERMINAL**
Adapts to smaller terminals with a compact layout.

</td>
  </tr>
</table>

> No power-ups, no enemies, no unnecessary mechanics. Just nostalgia.

<img src="assets/divider.svg" alt="" width="100%">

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

Start playing:

```bash
metopoe
```

The installers resolve the release through the GitHub API, verify that the
expected asset exists in it, check the downloaded size, and only then install.
No Rust or Cargo is required. To install a specific version instead of the
latest release:

```powershell
# Windows PowerShell (after downloading install.ps1)
.\install.ps1 -Version 1.0.0
```

```bash
# Ubuntu / Linux
METOPOE_VERSION=1.0.0 bash install.sh
```

### Download a release

Prebuilt standalone executables for Windows and Ubuntu are on the [Releases page](https://github.com/VijaySathappan79/MetopoeCLI/releases).
Each asset also has a `.sha256` checksum file next to it.

| Operating system | Release asset | Contents |
|:---|:---|:---|
| Windows x64 | `metopoe-x86_64-pc-windows-msvc.zip` | `metopoe.exe` (installs to `%LOCALAPPDATA%\Programs\metopoe`) |
| Ubuntu / Linux x86_64 | `metopoe-x86_64-unknown-linux-gnu.tar.gz` | `metopoe` (installs to `~/.local/bin`) |

> The one-command installers need a **published release** with these assets.
> Until the first release is published they stop with a
> "No published GitHub release was found" message instead of failing obscurely.

### For maintainers: publishing a release

Releases are built by GitHub Actions (`.github/workflows/release.yml`) for
Windows x64 and Ubuntu/Linux x64 whenever a `v*` tag is pushed. The tag must
match the `version` in `Cargo.toml`, or the workflow refuses to publish.

```bash
# 1. Bump `version` in Cargo.toml (e.g. to 1.0.0) and commit
# 2. Tag and push:
git tag v1.0.0
git push origin v1.0.0
# 3. Wait for the Release workflow, then confirm the assets exist on:
#    https://github.com/VijaySathappan79/MetopoeCLI/releases
```

The workflow can also be run manually from the Actions tab to build the
binaries as workflow artifacts without publishing a release.

### Build from source

Requires [Rust](https://rustup.rs) (stable, 2021 edition).

```bash
git clone https://github.com/VijaySathappan79/MetopoeCLI.git
cd MetopoeCLI
cargo run --release
```

Build the binary only (output in `target/release/`):

```bash
cargo build --release
```

> **Tip:** use a terminal with Unicode support for the best LCD look.

<img src="assets/divider.svg" alt="" width="100%">

## Controls

| Key | Action |
|:---|:---|
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>←</kbd> <kbd>→</kbd> / <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> | Move |
| <kbd>P</kbd> / <kbd>Esc</kbd> | Pause or resume |
| <kbd>R</kbd> | Restart |
| <kbd>Q</kbd> | Quit to menu / quit app |
| <kbd>Enter</kbd> | Start, retry or resume |
| <kbd>T</kbd> | Toggle LCD theme (menu) |
| <kbd>M</kbd> | Toggle retro sound (terminal bell) |
| <kbd>L</kbd> | High scores |

## Difficulty

| Level | Behavior |
|:---|:---|
| **Easy** | Relaxed start, speed ramps up as you eat |
| **Normal** | The balanced default, speed ramps up as you eat |
| **Hard** | Fast start, speed ramps up as you eat |

High scores are tracked separately for each level.

<img src="assets/divider.svg" alt="" width="100%">

## Save Data

High scores, settings and the local leaderboard are stored as JSON:

| OS | Location |
|:---|:---|
| Windows | `%APPDATA%\snake3310\scores.json` |
| macOS | `~/Library/Application Support/snake3310/scores.json` |
| Linux | `~/.local/share/snake3310/scores.json` |

Override the location with the `METOPOE_DATA_DIR` environment variable (the legacy `SNAKE3310_DATA_DIR` spelling is also accepted). The `snake3310` folder name is kept so existing save files are found unchanged.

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

<img src="assets/divider.svg" alt="" width="100%">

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
├── assets/
│   ├── banner.svg     # Animated README banner
│   └── divider.svg    # Animated README section divider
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

```mermaid
flowchart LR
    main[main.rs<br/>app loop & screens] --> input[input.rs]
    main --> game[game.rs<br/>engine]
    main --> ui[ui.rs<br/>Ratatui]
    main --> score[score.rs<br/>JSON saves]
    game --> snake[snake.rs]
    game --> food[food.rs]
    game --> collision[collision.rs]
```

- **`game.rs`** drives the tick loop, difficulty and speed ramping.
- **`snake.rs`** handles the body, buffered turns and growth.
- **`food.rs`** spawns pellets only on free cells.
- **`collision.rs`** detects wall and self hits.
- **`score.rs`** loads and saves high scores and the leaderboard.
- **`ui.rs`** renders everything, including themes and the boot animation.
- **`input.rs`** maps raw key events to game actions.

</details>

<img src="assets/divider.svg" alt="" width="100%">

## Contributing

Contributions are welcome.

1. **Fork** the repository with the Fork button on GitHub.
2. **Clone** your fork:
   ```bash
   git clone https://github.com/<your-username>/MetopoeCLI.git
   cd MetopoeCLI
   ```
3. **Create a branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```
4. **Make your changes** and check them:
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
6. **Open a Pull Request** against `main` describing what changed and why.

<details>
<summary><b>Reporting bugs</b></summary>

<br>

Please [open an issue](https://github.com/VijaySathappan79/MetopoeCLI/issues) and include:

- Operating system and terminal emulator
- Terminal size (columns x rows)
- Steps to reproduce
- Expected vs. actual behavior
- A screenshot, if it helps

</details>

Keep changes focused and in the spirit of the project: classic Snake, nothing more.

<img src="assets/divider.svg" alt="" width="100%">

## Roadmap

| Status | Item |
|:---:|:---|
| ✅ Done | Classic Snake gameplay with walls and self-collision |
| ✅ Done | Easy, Normal and Hard difficulty with speed ramping |
| ✅ Done | Per-difficulty high scores and local top 10 leaderboard |
| ✅ Done | Nokia green LCD and black-and-white themes |
| ✅ Done | Pause, resume and restart |
| ✅ Done | Game over screen with new-best indicator |
| ✅ Done | Optional terminal-bell sound |
| ✅ Done | Compact layout for small terminals |
| ✅ Done | One-command installers for Windows and Linux (first GitHub Release pending — maintainers push a `v*` tag) |
| 🔜 Planned | Prebuilt macOS release and installer |
| 🔜 Planned | Additional retro color themes |
| 🔜 Planned | Automated tests for the game engine |
| 💡 Idea | Optional Nokia-style maze levels |
| 💡 Idea | Gamepad support |

Planned and idea items are **not implemented yet**.

## License

Released under the **MIT License**. See [LICENSE](LICENSE) for details.

## Acknowledgements

- Inspired by *Snake* on the Nokia 3310, originally created for Nokia phones by Taneli Armanto.
- Built with [Ratatui](https://ratatui.rs) and [Crossterm](https://github.com/crossterm-rs/crossterm).

MetopoeCLI is an independent fan project. It is **not affiliated with, endorsed by, or sponsored by Nokia** or HMD Global. Nokia and 3310 are trademarks of their respective owners.

<img src="assets/divider.svg" alt="" width="100%">

<div align="center">

**The Classic Never Dies.**

If you enjoy the game, consider giving the repo a star.

</div>