use crate::board::{Board, Pos};
use crate::solver::{solve_with_options, SolveMode, SolveOptions, SolveResult};

#[derive(Clone, Debug)]
pub struct AiSolver {
    options: SolveOptions,
}

impl Default for AiSolver {
    fn default() -> Self {
        Self {
            options: SolveOptions {
                mode: SolveMode::Auto,
                max_nullity_enum: 22,
            },
        }
    }
}

impl AiSolver {
    pub fn new(options: SolveOptions) -> Self {
        Self { options }
    }

    pub fn solve(&self, board: &Board) -> SolveResult {
        solve_with_options(board, &self.options)
    }

    pub fn hint(&self, board: &Board) -> Option<Pos> {
        match self.solve(board) {
            SolveResult::Solved(sol) => sol.presses.first().map(|&idx| board.pos(idx)),
            SolveResult::Unsolvable => None,
        }
    }

    pub fn autoplay(&self, board: &mut Board) -> SolveResult {
        let result = self.solve(board);
        if let SolveResult::Solved(sol) = &result {
            board.apply_presses(sol.presses.iter().copied());
        }
        result
    }
}
