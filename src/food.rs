use rand::Rng;

use crate::snake::{Pos, Snake};

/// The food pellet. One cell at a time, like the original.
#[derive(Clone, Copy, Debug)]
pub struct Food {
    pos: Pos,
}

impl Food {
    /// Pick a random free cell. Returns `None` only when the board is full.
    pub fn spawn(width: i32, height: i32, snake: &Snake) -> Option<Self> {
        let mut free = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                let pos = Pos::new(x, y);
                if !snake.occupies(pos) {
                    free.push(pos);
                }
            }
        }

        if free.is_empty() {
            return None;
        }

        let index = rand::thread_rng().gen_range(0..free.len());
        Some(Self { pos: free[index] })
    }

    pub fn pos(self) -> Pos {
        self.pos
    }
}
