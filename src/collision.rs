use crate::snake::{Pos, Snake};

/// The wall is the edge of the LCD playfield.
pub fn hits_self(head: Pos, snake: &Snake) -> bool {
    snake.segments().skip(1).any(|segment| segment == head)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_body_is_hit() {
        let snake = Snake::spawn(Pos::new(10, 10));
        assert!(hits_self(Pos::new(9, 10), &snake));
        assert!(!hits_self(Pos::new(10, 10), &snake));
    }
}
