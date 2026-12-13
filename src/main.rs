use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;

mod collision;
mod food;
mod game;
mod input;
mod score;
mod snake;
mod ui;

use game::{Difficulty, Game, GameEvent, GameState};
use input::Action;
use score::{BoardSize, ScoreStore};
use snake::Direction;
use ui::Theme;

const BOOT_SECONDS: f32 = 1.6;
const DEFAULT_PLAYER: &str = "PLAYER";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Boot,
    Menu,
    Play,
    Scores,
    Settings,
    HowToPlay,
}

pub(crate) const MENU_ITEMS: &[&str] = &[
    "START GAME",
    "SELECT DIFFICULTY",
    "HIGH SCORES",
    "HOW TO PLAY",
    "SETTINGS",
    "EXIT",
];

const SETTINGS_ITEMS: &[&str] = &[
    "DIFFICULTY",
    "THEME",
    "SOUND",
    "ANIMATION",
    "BOARD SIZE",
    "BACK",
];

const PAUSE_ITEMS: &[&str] = &["RESUME", "RESTART", "MAIN MENU"];
const GAME_OVER_ITEMS: &[&str] = &["PLAY AGAIN", "MAIN MENU", "EXIT"];

struct App {
    running: bool,
    screen: Screen,
    store: ScoreStore,
    theme: Theme,
    sound: bool,
    animation: bool,
    difficulty: Difficulty,
    board_size: BoardSize,
    player_name: String,
    game: Option<Game>,
    boot_started: Instant,
    frames: u64,
    new_best: bool,
    run_recorded: bool,
    too_small: bool,
    menu_selected: usize,
    settings_selected: usize,
    pause_selected: usize,
    game_over_selected: usize,
}

impl App {
    fn new() -> Self {
        let store = ScoreStore::load();
        let settings = store.settings.clone();

        Self {
            running: true,
            screen: Screen::Boot,
            theme: settings.theme,
            sound: settings.sound,
            animation: settings.animation,
            difficulty: settings.difficulty,
            board_size: settings.board_size,
            player_name: DEFAULT_PLAYER.to_string(),
            store,
            game: None,
            boot_started: Instant::now(),
            frames: 0,
            new_best: false,
            run_recorded: false,
            too_small: false,
            menu_selected: 0,
            settings_selected: 0,
            pause_selected: 0,
            game_over_selected: 0,
        }
    }

    fn run(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> io::Result<()> {
        while self.running {
            let now = Instant::now();
            self.frames = self.frames.wrapping_add(1);

            if self.screen == Screen::Boot
                && now.duration_since(self.boot_started).as_secs_f32() >= BOOT_SECONDS
            {
                self.screen = Screen::Menu;
            }

            let size = terminal.size()?;
            self.note_terminal_size(Rect::new(0, 0, size.width, size.height), now);
            self.tick_game(now);

            terminal.draw(|frame| self.draw(frame))?;

            if !self.running {
                break;
            }

            let timeout = match self.screen {
                Screen::Play => Duration::from_millis(16),
                Screen::Boot => Duration::from_millis(30),
                _ => Duration::from_millis(50),
            };

            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key, now);
                    }
                }
            }
        }

        Ok(())
    }

    fn note_terminal_size(&mut self, size: Rect, now: Instant) {
        let fits = ui::fits(size);
        if !fits && !self.too_small && self.screen == Screen::Play {
            if let Some(game) = self.game.as_mut() {
                if game.state() == GameState::Running {
                    game.toggle_pause(now);
                }
            }
        }
        self.too_small = !fits;
    }

    fn draw(&self, frame: &mut ratatui::Frame) {
        match self.screen {
            Screen::Boot => {
                let progress = Instant::now()
                    .duration_since(self.boot_started)
                    .as_secs_f32()
                    / BOOT_SECONDS;
                ui::draw_boot(frame, self.theme, progress.clamp(0.0, 1.0), self.frames);
            }
            Screen::Menu => ui::draw_menu(
                frame,
                self.theme,
                self.difficulty,
                self.board_size,
                self.store.best(self.difficulty),
                self.sound,
                self.menu_selected,
            ),
            Screen::Scores => ui::draw_scores(frame, self.theme, &self.store),
            Screen::Settings => ui::draw_settings(
                frame,
                self.theme,
                self.difficulty,
                self.theme,
                self.sound,
                self.animation,
                self.board_size,
                self.settings_selected,
            ),
            Screen::HowToPlay => ui::draw_how_to_play(frame, self.theme),
            Screen::Play => {
                if let Some(game) = &self.game {
                    ui::draw_game(
                        frame,
                        self.theme,
                        game,
                        self.store.best(game.difficulty()),
                        self.new_best,
                        self.frames,
                        self.animation,
                        self.pause_selected,
                        self.game_over_selected,
                    );
                } else {
                    ui::draw_menu(
                        frame,
                        self.theme,
                        self.difficulty,
                        self.board_size,
                        self.store.best(self.difficulty),
                        self.sound,
                        self.menu_selected,
                    );
                }
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent, now: Instant) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.running = false;
            return;
        }

        if self.screen == Screen::Boot {
            self.screen = Screen::Menu;
            return;
        }

        let action = input::action(key);
        if action == Action::None {
            return;
        }

        // Global shortcuts available from most screens.
        match action {
            Action::Theme => {
                self.toggle_theme();
                return;
            }
            Action::Sound => {
                self.toggle_sound();
                return;
            }
            _ => {}
        }

        match self.screen {
            Screen::Boot => {}
            Screen::Menu => self.handle_menu(action),
            Screen::Scores => self.handle_scores(action),
            Screen::Settings => self.handle_settings(action),
            Screen::HowToPlay => self.handle_how_to_play(action),
            Screen::Play => self.handle_play(action, now),
        }
    }

    // -----------------------------------------------------------------------
    // Menu
    // -----------------------------------------------------------------------

    fn handle_menu(&mut self, action: Action) {
        match action {
            Action::Up => {
                self.menu_selected = self.menu_selected.saturating_sub(1);
            }
            Action::Down => {
                self.menu_selected = (self.menu_selected + 1).min(MENU_ITEMS.len() - 1);
            }
            Action::Left | Action::Right => {
                self.adjust_menu_setting(action == Action::Right);
            }
            Action::Confirm => self.confirm_menu(),
            Action::Scores => self.screen = Screen::Scores,
            Action::Settings => self.screen = Screen::Settings,
            Action::HowToPlay => self.screen = Screen::HowToPlay,
            Action::Quit => self.running = false,
            Action::Back => self.running = false,
            _ => {}
        }
    }

    fn adjust_menu_setting(&mut self, forward: bool) {
        match self.menu_selected {
            1 => {
                // SELECT DIFFICULTY
                self.difficulty = if forward {
                    self.difficulty.next()
                } else {
                    self.difficulty.previous()
                };
                self.store.settings.difficulty = self.difficulty;
                let _ = self.store.save();
            }
            5 => {
                // BOARD SIZE not a top menu item; ignore
            }
            _ => {}
        }
    }

    fn confirm_menu(&mut self) {
        match self.menu_selected {
            0 => self.start_game(),
            2 => self.screen = Screen::Scores,
            3 => self.screen = Screen::HowToPlay,
            4 => self.screen = Screen::Settings,
            5 => self.running = false,
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Scores
    // -----------------------------------------------------------------------

    fn handle_scores(&mut self, action: Action) {
        match action {
            Action::Back | Action::Confirm | Action::Scores => self.screen = Screen::Menu,
            Action::Quit => self.running = false,
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Settings
    // -----------------------------------------------------------------------

    fn handle_settings(&mut self, action: Action) {
        match action {
            Action::Up => {
                self.settings_selected = self.settings_selected.saturating_sub(1);
            }
            Action::Down => {
                self.settings_selected = (self.settings_selected + 1).min(SETTINGS_ITEMS.len() - 1);
            }
            Action::Left | Action::Right => {
                self.adjust_setting(action == Action::Right);
            }
            Action::Confirm | Action::Back => {
                if self.settings_selected == SETTINGS_ITEMS.len() - 1 {
                    self.screen = Screen::Menu;
                }
            }
            Action::Quit => self.running = false,
            _ => {}
        }
    }

    fn adjust_setting(&mut self, forward: bool) {
        match self.settings_selected {
            0 => {
                self.difficulty = if forward {
                    self.difficulty.next()
                } else {
                    self.difficulty.previous()
                };
                self.store.settings.difficulty = self.difficulty;
            }
            1 => {
                self.theme = self.theme.next();
                self.store.settings.theme = self.theme;
            }
            2 => {
                self.sound = !self.sound;
                self.store.settings.sound = self.sound;
            }
            3 => {
                self.animation = !self.animation;
                self.store.settings.animation = self.animation;
            }
            4 => {
                self.board_size = if forward {
                    self.board_size.next()
                } else {
                    self.board_size.previous()
                };
                self.store.settings.board_size = self.board_size;
            }
            _ => {}
        }
        self.store.settings.difficulty = self.difficulty;
        self.store.settings.theme = self.theme;
        self.store.settings.sound = self.sound;
        self.store.settings.animation = self.animation;
        self.store.settings.board_size = self.board_size;
        let _ = self.store.save();
    }

    // -----------------------------------------------------------------------
    // How to play
    // -----------------------------------------------------------------------

    fn handle_how_to_play(&mut self, action: Action) {
        match action {
            Action::Back | Action::Confirm | Action::Quit => self.screen = Screen::Menu,
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Play
    // -----------------------------------------------------------------------

    fn handle_play(&mut self, action: Action, now: Instant) {
        let Some(state) = self.game.as_ref().map(Game::state) else {
            self.screen = Screen::Menu;
            return;
        };

        match action {
            Action::Up | Action::Down | Action::Left | Action::Right => {
                if state == GameState::Paused {
                    Self::navigate_overlay(&mut self.pause_selected, action, PAUSE_ITEMS.len());
                } else if state == GameState::Over {
                    Self::navigate_overlay(&mut self.game_over_selected, action, GAME_OVER_ITEMS.len());
                } else {
                    if let Some(dir) = action_to_direction(action) {
                        self.turn(dir);
                    }
                }
            }
            Action::Confirm => {
                if state == GameState::Paused {
                    self.confirm_pause();
                } else if state == GameState::Over {
                    self.confirm_game_over();
                }
            }
            Action::Pause => {
                if let Some(game) = self.game.as_mut() {
                    game.toggle_pause(now);
                }
            }
            Action::Back => {
                if state == GameState::Over {
                    self.return_to_menu();
                } else if let Some(game) = self.game.as_mut() {
                    game.toggle_pause(now);
                }
            }
            Action::Restart => self.start_game(),
            Action::Quit => self.quit_run(),
            Action::Scores | Action::None => {}
            _ => {}
        }
    }

    fn navigate_overlay(selected: &mut usize, action: Action, len: usize) {
        match action {
            Action::Up | Action::Left => *selected = selected.saturating_sub(1),
            Action::Down | Action::Right => *selected = (*selected + 1).min(len - 1),
            _ => {}
        }
    }

    fn confirm_pause(&mut self) {
        match self.pause_selected {
            0 => {
                if let Some(game) = self.game.as_mut() {
                    game.toggle_pause(Instant::now());
                }
            }
            1 => self.start_game(),
            2 => self.return_to_menu(),
            _ => {}
        }
        self.pause_selected = 0;
    }

    fn confirm_game_over(&mut self) {
        match self.game_over_selected {
            0 => self.start_game(),
            1 => self.return_to_menu(),
            2 => self.running = false,
            _ => {}
        }
        self.game_over_selected = 0;
    }

    fn turn(&mut self, direction: Direction) {
        if let Some(game) = self.game.as_mut() {
            game.turn(direction);
        }
    }

    fn toggle_theme(&mut self) {
        self.theme = self.theme.next();
        self.store.settings.theme = self.theme;
        let _ = self.store.save();
    }

    fn toggle_sound(&mut self) {
        self.sound = !self.sound;
        self.store.settings.sound = self.sound;
        let _ = self.store.save();
        self.beep();
    }

    fn start_game(&mut self) {
        let (grid_w, grid_h) = self.board_size.dims();
        self.game = Some(Game::new(self.difficulty, grid_w, grid_h));
        self.screen = Screen::Play;
        self.new_best = false;
        self.run_recorded = false;
        self.pause_selected = 0;
        self.game_over_selected = 0;
        self.store.settings.difficulty = self.difficulty;
        self.store.settings.board_size = self.board_size;
        let _ = self.store.save();
    }

    fn return_to_menu(&mut self) {
        self.game = None;
        self.screen = Screen::Menu;
        self.new_best = false;
        self.run_recorded = false;
        self.pause_selected = 0;
        self.game_over_selected = 0;
    }

    /// Quitting mid-run still counts the score, so an accidental [Q] never
    /// throws away a personal best.
    fn quit_run(&mut self) {
        if !self.run_recorded {
            if let Some(game) = &self.game {
                if game.score() > 0 {
                    self.new_best = self.store.record(
                        &self.player_name,
                        game.score(),
                        game.difficulty(),
                        self.board_size,
                    );
                }
            }
            self.run_recorded = true;
            let _ = self.store.save();
        }
        self.return_to_menu();
    }

    fn tick_game(&mut self, now: Instant) {
        if self.screen != Screen::Play {
            return;
        }

        let event = self.game.as_mut().and_then(|game| game.update(now));
        if let Some(event) = event {
            match event {
                GameEvent::Ate => self.beep(),
                GameEvent::Died => {
                    self.beep();
                    if let Some(game) = &self.game {
                        self.new_best = self.store.record(
                            &self.player_name,
                            game.score(),
                            game.difficulty(),
                            self.board_size,
                        );
                    }
                    self.run_recorded = true;
                    let _ = self.store.save();
                }
            }
        }
    }

    /// The terminal bell: a tiny, dependency-free retro blip.
    fn beep(&self) {
        if !self.sound || self.screen == Screen::Boot {
            return;
        }
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x07");
        let _ = stdout.flush();
    }
}

fn action_to_direction(action: Action) -> Option<Direction> {
    match action {
        Action::Up => Some(Direction::Up),
        Action::Down => Some(Direction::Down),
        Action::Left => Some(Direction::Left),
        Action::Right => Some(Direction::Right),
        _ => None,
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("snake3310 {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return Ok(());
    }

    let mut terminal = ratatui::init();
    let mut app = App::new();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}

fn print_help() {
    println!(
        "\
SNAKE // 3310 — the classic never dies.

USAGE:
    snake3310              Start the game
    snake3310 --help       Show this help
    snake3310 --version    Print the version

CONTROLS:
    Arrows / WASD     Move / navigate
    Enter             Start, confirm, resume
    P / Esc           Pause or resume
    R                 Restart
    Q                 Quit to menu / quit app
    T                 Toggle LCD theme
    M                 Toggle retro sound
    L                 High scores
    G                 Settings
    H                 How to play

SAVE DATA:
    {path}

High scores, settings and the local leaderboard are stored as JSON.",
        path = score::save_path().display()
    );
}
