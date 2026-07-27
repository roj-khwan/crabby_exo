use std::fmt;
use crate::vector::{Vector2Int};
use itertools::{iproduct};

pub struct Board {
    pub size: usize,
    pub side: u8,
    raw_board: Vec<u8>,
}

impl Board {
    pub fn new(size_: usize) -> Self {
        Board {
            size: size_,
            side: 0,
            raw_board: vec![0; size_ * size_],
        }
    }
    pub fn display(&self, select: Option<Vector2Int>) {
        for (y, x) in iproduct!(0..self.size, 0..self.size) {
            let mut piece = match self.raw_board[x + y * self.size] {
                0 => " ",
                1 => "O",
                2 => "X",
                _ => "E",
            };
            
            let is_selected = select.is_some_and(|s| s.x == x as i32 && s.y == y as i32);

            if is_selected { 
                print!(">{}<", piece); 
            }
            else { 
                print!("[{}]", piece); 
            }

            if x == self.size - 1
            { 
                print!("\r{}", if y == (self.size - 1) {""} else {"\n"}); 
            }
        }
    }
    pub fn place(
        &mut self,
        select: Vector2Int
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.raw_board[select.x as usize + select.y as usize * self.size] = self.side + 1;
        Ok(())
    }
}
