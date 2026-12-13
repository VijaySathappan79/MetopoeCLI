use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::collision;
use crate::food::Food;
use crate::snake::{Direction, Pos, Snake};

/// Playfield size in game cells. The LCD renders each cell two terminal
/// columns wide so the pixels look square.
#[allow(dead_code)]
pub const DEFAULT_GRID_W: i32 = 30;
#[allow(dead_code)]
pub const DEFAULT_GRID_H: i32 = 15;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    pub const fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Hard => "HARD",
        }
    }

    /// Milliseconds between steps at the beginning of a run.
    pub const fn base_tick_ms(self) -> u64 {
        match self {
            Difficulty::Easy => 175,
            Difficulty::Normal => 135,
            Difficulty::Hard => 105,
        }
    }

    /// The snake never gets faster than this.
    pub const fn min_tick_ms(self) -> u64 {
        match self {
            Difficulty::Easy => 95,
            Difficulty::Normal => 70,
            Difficulty::Hard => 55,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Difficulty::Easy => Difficulty::Normal,
            Difficulty::Normal => Difficulty::Hard,
            Difficulty::Hard => Difficulty::Easy,
        }
    }

    pub const fn previous(self) -> Self {
        match self {
            Difficulty::Easy => Difficulty::Hard,
            Difficulty::Normal => Difficulty::Easy,
            Difficulty::Hard => Difficulty::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Running,
    Paused,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent {
    Ate,
    Died,
}

/// The classic Nokia Snake engine: continuous movement, one pellet, growing
/// body, walls and self-collision. No power-ups, by design.
pub struct Game {
    snake: Snake,
    food: Option<Food>,
    score: u32,
    food_eaten: u32,
    difficulty: Difficulty,
    grid_w: i32,
    grid_h: i32,
    state: GameState,
    last_tick: Instant,
}

impl Game {
    pub fn new(difficulty: Difficulty, grid_w: i32, grid_h: i32) -> Self {
        let snake = Snake::spawn(Pos::new(grid_w / 2, grid_h / 2));
        let food = Food::spawn(grid_w, grid_h, &snake);

        Self {
            snake,
            food,
            score: 0,
            food_eaten: 0,
            difficulty,
            grid_w,
            grid_h,
            state: GameState::Running,
            last_tick: Instant::now(),
        }
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn grid_w(&self) -> i32 {
        self.grid_w
    }

    pub fn grid_h(&self) -> i32 {
        self.grid_h
    }

    pub fn snake(&self) -> &Snake {
        &self.snake
    }

    pub fn food(&self) -> Option<Pos> {
        self.food.map(Food::pos)
    }

    /// Speed ramps up with every pellet, then plateaus at the difficulty cap.
    pub fn tick_ms(&self) -> u64 {
        let base = self.difficulty.base_tick_ms();
        let floor = self.difficulty.min_tick_ms();
        base.saturating_sub(self.food_eaten as u64 * 4).max(floor)
    }

    pub fn level(&self) -> u32 {
        1 + self.food_eaten / 3
    }

    pub fn turn(&mut self, direction: Direction) {
        if self.state == GameState::Running {
            self.snake.turn(direction);
        }
    }

    /// Pause or resume. Resuming resets the tick clock so the game does not
    /// jump forward after a pause.
    pub fn toggle_pause(&mut self, now: Instant) {
        match self.state {
            GameState::Running => self.state = GameState::Paused,
            GameState::Paused => {
                self.state = GameState::Running;
                self.last_tick = now;
            }
            GameState::Over => {}
        }
    }

    /// Returns a gameplay event when something audible or score-worthy
    /// happened on this tick.
    pub fn update(&mut self, now: Instant) -> Option<GameEvent> {
        if self.state != GameState::Running {
            return None;
        }

        if now.duration_since(self.last_tick) < Duration::from_millis(self.tick_ms()) {
            return None;
        }
        self.last_tick = now;

        self.step()
    }

    fn step(&mut self) -> Option<GameEvent> {
        let mut next = self.snake.next_head();
        // Portal walls: wrap around to the opposite side instead of dying.
        next.x = next.x.rem_euclid(self.grid_w);
        next.y = next.y.rem_euclid(self.grid_h);

        let eats = self.food.map(|food| food.pos() == next).unwrap_or(false);

        if eats {
            self.snake.grow();
        }

        let head = self.snake.advance_to(next);

        if collision::hits_self(head, &self.snake) {
            self.state = GameState::Over;
            return Some(GameEvent::Died);
        }

        if eats {
            self.score += 1;
            self.food_eaten += 1;
            self.food = Food::spawn(self.grid_w, self.grid_h, &self.snake);

            // A completely filled board is a win; there is nowhere left to put
            // the next pellet, so the classic run ends here.
            if self.food.is_none() {
                self.state = GameState::Over;
            }

            return Some(GameEvent::Ate);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_running_at_zero() {
        let game = Game::new(Difficulty::Normal, DEFAULT_GRID_W, DEFAULT_GRID_H);
        assert_eq!(game.state(), GameState::Running);
        assert_eq!(game.score(), 0);
        assert_eq!(game.snake().len(), 3);
        assert!(game.food().is_some());
    }

    #[test]
    fn difficulty_cycles() {
        assert_eq!(Difficulty::Normal.next(), Difficulty::Hard);
        assert_eq!(Difficulty::Normal.previous(), Difficulty::Easy);
        assert_eq!(Difficulty::Hard.next(), Difficulty::Easy);
    }

    #[test]
    fn respects_grid_dimensions() {
        let game = Game::new(Difficulty::Normal, 24, 12);
        assert_eq!(game.grid_w(), 24);
        assert_eq!(game.grid_h(), 12);
    }
}
