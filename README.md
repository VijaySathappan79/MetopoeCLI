# SNAKE // 3310

The classic Nokia 3310 Snake, rebuilt as a beautiful terminal arcade game.

```
╔═══════════════════════════════════════════╗
║              SNAKE // 3310               ║
║                                          ║
║  SCORE: 120              BEST: 450       ║
║                                          ║
║  ┌────────────────────────────────────┐  ║
║  │                                    │  ║
║  │       █████                        │  ║
║  │            █      ●                 │  ║
║  │            █                       │  ║
║  └────────────────────────────────────┘  ║
║                                          ║
║          ↑                               ║
║       ←  ↓  →                            ║
║       [P] PAUSE    [Q] QUIT              ║
╚═══════════════════════════════════════════╝
```

The classic never dies.

## Gameplay

![10 seconds of gameplay](media/gameplay.gif)

[Watch the MP4](media/gameplay.mp4) · [All screenshots](media/screenshots/)

| Menu | Gameplay |
|---|---|
| ![Menu](media/screenshots/02-menu.png) | ![Gameplay](media/screenshots/03-gameplay.png) |

## Features

| Feature | Description |
|---|---|
| Classic Mode | Original Nokia Snake gameplay — continuous movement, growing body, walls and self-collision |
| High Score | Personal best saved per difficulty |
| Difficulty | Easy, Normal, Hard — speed ramps up as you eat |
| Retro Theme | Nokia green LCD monochrome theme, plus black-and-white |
| Pause / Restart | Pause and resume, or restart instantly |
| Game Over | Final score, new-best star, replay option |
| Leaderboard | Local top 10 scores with dates |
| Terminal Resize | Adapts to smaller terminals with a compact layout |

No power-ups, no enemies, no unnecessary mechanics — just nostalgia.

## Installation

### One-command install

**Windows PowerShell**
```powershell
irm https://raw.githubusercontent.com/USERNAME/snake-3310/main/install.ps1 | iex
```

**Ubuntu / Linux**
```bash
curl -fsSL https://raw.githubusercontent.com/USERNAME/snake-3310/main/install.sh | bash
```

Then start playing:
```bash
snake3310
```

No Rust, Python, Node.js, or additional dependencies required.

### From source

```bash
git clone https://github.com/USERNAME/snake-3310.git
cd snake-3310
cargo run --release
```

## Controls

| Key | Action |
|---|---|
| Arrows / WASD | Move |
| P / Esc | Pause or resume |
| R | Restart |
| Q | Quit to menu / quit app |
| Enter | Start, retry, or resume |
| T | Toggle LCD theme (menu) |
| M | Toggle retro sound (terminal bell) |
| L | High scores |

## Save Data

High scores, settings, and the local leaderboard are stored as JSON:

- **Windows:** `%APPDATA%\snake3310\scores.json`
- **macOS:** `~/Library/Application Support/snake3310/scores.json`
- **Linux:** `~/.local/share/snake3310/scores.json`

Override with the `SNAKE3310_DATA_DIR` environment variable.

## Project Structure

```
snake-3310/
├── src/
│   ├── main.rs      # App lifecycle, screens, input loop
│   ├── game.rs      # Snake engine, difficulty, speed ramping
│   ├── snake.rs     # Snake body, turn buffering, growth
│   ├── food.rs      # Pellet spawning on free cells
│   ├── input.rs     # Key-to-action mapping
│   ├── collision.rs # Wall and self-collision
│   ├── score.rs     # JSON persistence, high scores, leaderboard
│   └── ui.rs        # Ratatui rendering, themes, boot animation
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

## Technology Stack

| Component | Technology |
|---|---|
| Language | Rust 2021 |
| Terminal rendering | Ratatui 0.29 |
| Keyboard input | Crossterm 0.28 |
| Randomness | Rand 0.8 |
| Serialization | Serde + serde_json |
| Build | Cargo |
| Distribution | GitHub Releases |

Compile standalone executables for Windows and Ubuntu — players need nothing installed.

## License

MIT. See [LICENSE](LICENSE).
