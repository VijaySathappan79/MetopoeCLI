use std::collections::VecDeque;

/// A position on the playfield grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// The four directions the snake can travel in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// The snake body. The front of the deque is the head.
///
/// Turns are buffered (up to two) so quick key presses are never lost and a
/// 180-degree turn is impossible.
pub struct Snake {
    body: VecDeque<Pos>,
    direction: Direction,
    pending_growth: u32,
    turns: VecDeque<Direction>,
}

impl Snake {
    pub fn spawn(head: Pos) -> Self {
        let mut body = VecDeque::with_capacity(8);
        body.push_back(head);
        body.push_back(Pos::new(head.x - 1, head.y));
        body.push_back(Pos::new(head.x - 2, head.y));

        Self {
            body,
            direction: Direction::Right,
            pending_growth: 0,
            turns: VecDeque::with_capacity(2),
        }
    }

    pub fn head(&self) -> Pos {
        // The snake always has at least one segment.
        *self.body.front().expect("snake body is never empty")
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.body.len()
    }

    pub fn segments(&self) -> impl Iterator<Item = Pos> + '_ {
        self.body.iter().copied()
    }

    /// Queue a turn. Reversing into your own neck is ignored, and at most two
    /// turns are buffered ahead of the current tick.
    pub fn turn(&mut self, direction: Direction) {
        if self.turns.len() >= 2 {
            return;
        }

        let last = self.turns.back().copied().unwrap_or(self.direction);
        if direction == last || direction == last.opposite() {
            return;
        }

        self.turns.push_back(direction);
    }

    /// Reserve one extra segment for the next advance.
    pub fn grow(&mut self) {
        self.pending_growth = self.pending_growth.saturating_add(1);
    }

    /// Where the head will be on the next tick, taking buffered turns into
    /// account without consuming them.
    pub fn next_head(&self) -> Pos {
        let direction = self.turns.front().copied().unwrap_or(self.direction);
        let (dx, dy) = direction.delta();
        let head = self.head();
        Pos::new(head.x + dx, head.y + dy)
    }

    /// Advance one tick. Returns the new head position.
    #[allow(dead_code)]
    pub fn advance(&mut self) -> Pos {
        if let Some(turn) = self.turns.pop_front() {
            self.direction = turn;
        }

        let (dx, dy) = self.direction.delta();
        let head = self.head();
        let next = Pos::new(head.x + dx, head.y + dy);
        self.body.push_front(next);

        if self.pending_growth > 0 {
            self.pending_growth -= 1;
        } else {
            self.body.pop_back();
        }

        next
    }

    /// Advance one tick to a pre-computed head position (e.g. wrapped around
    /// portal walls). Consumes any buffered turn so turn buffering stays
    /// consistent. Returns the new head position.
    pub fn advance_to(&mut self, next: Pos) -> Pos {
        if let Some(turn) = self.turns.pop_front() {
            self.direction = turn;
        }

        self.body.push_front(next);

        if self.pending_growth > 0 {
            self.pending_growth -= 1;
        } else {
            self.body.pop_back();
        }

        next
    }

    pub fn occupies(&self, position: Pos) -> bool {
        self.body.contains(&position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_has_three_segments() {
        let snake = Snake::spawn(Pos::new(10, 10));
        assert_eq!(snake.len(), 3);
        assert_eq!(snake.head(), Pos::new(10, 10));
    }

    #[test]
    fn ignores_reverse_turns() {
        let mut snake = Snake::spawn(Pos::new(10, 10));
        snake.turn(Direction::Left);
        assert_eq!(snake.next_head(), Pos::new(11, 10));
    }

    #[test]
    fn buffers_two_turns() {
        let mut snake = Snake::spawn(Pos::new(10, 10));
        snake.turn(Direction::Up);
        snake.turn(Direction::Left);
        snake.advance();
        assert_eq!(snake.head(), Pos::new(10, 9));
        snake.advance();
        assert_eq!(snake.head(), Pos::new(9, 9));
    }

    #[test]
    fn growth_adds_segment() {
        let mut snake = Snake::spawn(Pos::new(10, 10));
        snake.grow();
        snake.advance();
        assert_eq!(snake.len(), 4);
    }
}
