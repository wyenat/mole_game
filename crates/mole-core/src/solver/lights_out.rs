use crate::bitset::BitSet;
use crate::board::Board;
use crate::solver::gauss::AugmentedMatrix;
use crate::solver::policy::{Solution, SolveMode, SolveOptions, SolveResult};

pub fn solve(board: &Board) -> SolveResult {
    solve_with_options(board, &SolveOptions::default())
}

pub fn solve_with_options(board: &Board, options: &SolveOptions) -> SolveResult {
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
    let basis = matrix.nullspace_basis(&elim);
    let nullity = basis.len();

    let choose_optimal = match options.mode {
        SolveMode::Fast => false,
        SolveMode::Optimal => true,
        SolveMode::Auto => nullity <= options.max_nullity_enum,
    };

    let best = if choose_optimal {
        minimize_over_affine(&particular, &basis)
    } else {
        let mut current = particular.clone();
        greedy_improve(&mut current, &basis);
        current
    };

    let presses = best.iter_ones().collect::<Vec<_>>();
    let optimal = choose_optimal || nullity == 0;
    SolveResult::Solved(Solution {
        move_count: presses.len(),
        presses,
        optimal,
        nullity,
    })
}

fn minimize_over_affine(particular: &BitSet, basis: &[BitSet]) -> BitSet {
    let d = basis.len();
    if d == 0 {
        return particular.clone();
    }
    let limit = 1usize << d;
    let mut best = particular.clone();
    let mut best_weight = best.count_ones();
    let mut current = particular.clone();
    let mut current_weight = best_weight;
    let mut prev_gray = 0usize;

    for i in 1..limit {
        let gray = i ^ (i >> 1);
        let diff = prev_gray ^ gray;
        let bit = diff.trailing_zeros() as usize;
        current.xor_with(&basis[bit]);
        // update weight incrementally
        // recompute simply (d <= 22 makes this cheap; bitset count_ones is fast)
        current_weight = current.count_ones();
        if current_weight < best_weight {
            best = current.clone();
            best_weight = current_weight;
            if best_weight == 0 {
                break;
            }
        }
        prev_gray = gray;
    }
    // also consider all-zeros combination (already covered as i==0)
    let _ = current_weight;
    best
}

fn greedy_improve(solution: &mut BitSet, basis: &[BitSet]) {
    let mut improved = true;
    let mut weight = solution.count_ones();
    while improved {
        improved = false;
        for b in basis {
            let mut candidate = solution.clone();
            candidate.xor_with(b);
            let cw = candidate.count_ones();
            if cw < weight {
                *solution = candidate;
                weight = cw;
                improved = true;
            }
        }
    }
}
