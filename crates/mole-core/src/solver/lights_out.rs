use crate::board::Board;
use crate::solver::gauss::AugmentedMatrix;
use crate::solver::policy::{Solution, SolveOptions, SolveResult};

pub fn solve(board: &Board) -> SolveResult {
    solve_with_options(board, &SolveOptions::default())
}

pub fn solve_with_options(board: &Board, _options: &SolveOptions) -> SolveResult {
    let n = board.n();
    let total = n * n;
    let mut matrix = AugmentedMatrix::new(total);

    for y in 0..n {
        for x in 0..n {
            let row = y * n + x;
            for (dx, dy) in [(0i32, 0i32), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0 && ny >= 0 && nx < n as i32 && ny < n as i32 {
                    let col = (ny as usize) * n + (nx as usize);
                    matrix.set_a(row, col, true);
                }
            }
            matrix.set_b(row, board.has_mole(x, y));
        }
    }

    let elim = matrix.eliminate();
    if !elim.consistent {
        return SolveResult::Unsolvable;
    }
    let particular = matrix
        .particular_solution(&elim)
        .expect("consistent system has particular solution");
    let presses = particular.iter_ones().collect::<Vec<_>>();

    SolveResult::Solved(Solution {
        move_count: presses.len(),
        presses,
        optimal: false,
        nullity: 0,
    })
}
