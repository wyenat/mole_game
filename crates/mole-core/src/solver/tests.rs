use crate::board::Board;
use crate::solver::{solve_with_options, SolveMode, SolveOptions, SolveResult};

fn solve_and_apply(board: &mut Board) -> SolveResult {
    let res = solve_with_options(
        board,
        &SolveOptions {
            mode: SolveMode::Optimal,
            max_nullity_enum: 22,
        },
    );
    if let SolveResult::Solved(sol) = &res {
        board.apply_presses(sol.presses.iter().copied());
    }
    res
}

#[test]
fn empty_board() {
    let mut b = Board::new(3);
    let res = solve_and_apply(&mut b);
    match res {
        SolveResult::Solved(sol) => assert_eq!(sol.move_count, 0),
        SolveResult::Unsolvable => panic!("empty board should be solvable"),
    }
    assert!(b.is_solved());
}

#[test]
fn single_mole_1x1() {
    let mut b = Board::from_indices(1, &[0]).unwrap();
    let res = solve_and_apply(&mut b);
    assert!(matches!(res, SolveResult::Solved(_)));
    assert!(b.is_solved());
}

#[test]
fn random_sequences_are_solvable() {
    // Build board by applying random presses, then solver must clear it.
    let n = 4;
    for seed in 0..20u64 {
        let mut b = Board::new(n);
        // deterministic pseudo-random
        let mut x = seed.wrapping_add(1);
        for _ in 0..(n * n) {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let idx = (x >> 33) as usize % (n * n);
            b.toggle_index(idx);
        }
        let mut b2 = b.clone();
        let res = solve_and_apply(&mut b2);
        match res {
            SolveResult::Solved(_) => assert!(b2.is_solved(), "seed {seed} not solved"),
            SolveResult::Unsolvable => panic!("board generated from presses must be solvable"),
        }
    }
}

#[test]
fn map_3x3() {
    let mut b = crate::io::parse_map("3\n0 2 4 6 8 \n").unwrap();
    let res = solve_and_apply(&mut b);
    assert!(matches!(res, SolveResult::Solved(_)));
    assert!(b.is_solved());
}

#[test]
fn optimal_small() {
    // A center-only 3x3 needs 5 presses? known Lights Out center: 5.
    let mut b = Board::new(3);
    b.toggle(1, 1); // place mole by toggling? no, toggle flips; easier set via indices
    let b = Board::from_indices(3, &[4]).unwrap();
    let res = solve_with_options(
        &b,
        &SolveOptions {
            mode: SolveMode::Optimal,
            max_nullity_enum: 22,
        },
    );
    match res {
        SolveResult::Solved(sol) => {
            assert!(sol.move_count <= 5);
            let mut b2 = b.clone();
            b2.apply_presses(sol.presses.iter().copied());
            assert!(b2.is_solved());
        }
        SolveResult::Unsolvable => panic!("center should be solvable"),
    }
}
