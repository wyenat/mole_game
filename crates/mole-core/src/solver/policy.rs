use crate::board::{Board, Pos};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveMode {
    Fast,
    Optimal,
    Auto,
}

#[derive(Clone, Copy, Debug)]
pub struct SolveOptions {
    pub mode: SolveMode,
    pub max_nullity_enum: usize,
}

impl Default for SolveOptions {
    fn default() -> Self {
        Self {
            mode: SolveMode::Auto,
            max_nullity_enum: 22,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    pub presses: Vec<usize>,
    pub move_count: usize,
    pub optimal: bool,
    pub nullity: usize,
}

impl Solution {
    pub fn positions(&self, board: &Board) -> Vec<Pos> {
        self.presses.iter().map(|&idx| board.pos(idx)).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolveResult {
    Solved(Solution),
    Unsolvable,
}
