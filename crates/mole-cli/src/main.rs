use clap::{Parser, Subcommand};
use mole_core::ai::AiSolver;
use mole_core::io::{load_map, save_map};
use mole_core::solver::{solve_with_options, SolveMode, SolveOptions};
use mole_core::Board;
use rand::{Rng, SeedableRng};

#[derive(Parser, Debug)]
#[command(name = "mole", about = "Rust rewrite of wyenat/mole_game solver")]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Solve a map and print click positions
    Solve {
        #[arg(long)]
        map: String,
        #[arg(long, value_enum, default_value_t = ModeArg::Auto)]
        mode: ModeArg,
    },
    /// Show a map grid
    Show {
        #[arg(long)]
        map: String,
    },
    /// Apply presses from stdin (one "x y" per line) and show result
    Play {
        #[arg(long)]
        map: String,
    },
    /// Autoplay: solve and apply the solution
    Autoplay {
        #[arg(long)]
        map: String,
    },
    /// Generate a random solvable map by pressing random cells
    Generate {
        #[arg(long, default_value_t = 4)]
        n: usize,
        #[arg(long, default_value_t = 6)]
        presses: usize,
        #[arg(long)]
        out: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
    },
    /// Export a map to a file
    Export {
        #[arg(long)]
        map: String,
        #[arg(long)]
        out: String,
    },
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
enum ModeArg {
    Fast,
    Optimal,
    Auto,
}

impl From<ModeArg> for SolveMode {
    fn from(value: ModeArg) -> Self {
        match value {
            ModeArg::Fast => SolveMode::Fast,
            ModeArg::Optimal => SolveMode::Optimal,
            ModeArg::Auto => SolveMode::Auto,
        }
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match args.command {
        Command::Solve { map, mode } => {
            let board = load_map(map)?;
            let options = SolveOptions {
                mode: mode.into(),
                max_nullity_enum: 22,
            };
            match solve_with_options(&board, &options) {
                mole_core::solver::SolveResult::Solved(sol) => {
                    println!("moves: {}", sol.move_count);
                    println!("optimal: {}", sol.optimal);
                    println!("nullity: {}", sol.nullity);
                    for pos in sol.positions(&board) {
                        println!("({}, {})", pos.x, pos.y);
                    }
                }
                mole_core::solver::SolveResult::Unsolvable => {
                    println!("unsolvable");
                }
            }
        }
        Command::Show { map } => {
            let board = load_map(map)?;
            println!("{}", board.display());
        }
        Command::Play { map } => {
            let mut board = load_map(map)?;
            let input = std::io::read_to_string(std::io::stdin())?;
            for line in input.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() != 2 {
                    continue;
                }
                let x: usize = parts[0].parse()?;
                let y: usize = parts[1].parse()?;
                board.toggle(x, y);
            }
            println!("{}", board.display());
            println!(
                "{}",
                if board.is_solved() {
                    "solved"
                } else {
                    "not solved"
                }
            );
        }
        Command::Autoplay { map } => {
            let mut board = load_map(map)?;
            match AiSolver::default().autoplay(&mut board) {
                mole_core::solver::SolveResult::Solved(sol) => {
                    println!(
                        "applied {} presses (optimal={})",
                        sol.move_count, sol.optimal
                    );
                    println!("{}", board.display());
                    println!(
                        "{}",
                        if board.is_solved() {
                            "solved"
                        } else {
                            "not solved"
                        }
                    );
                }
                mole_core::solver::SolveResult::Unsolvable => println!("unsolvable"),
            }
        }
        Command::Generate {
            n,
            presses,
            out,
            seed,
        } => {
            let mut rng = match seed {
                Some(seed) => rand::rngs::StdRng::seed_from_u64(seed),
                None => rand::rngs::StdRng::from_entropy(),
            };
            let mut board = Board::new(n);
            for _ in 0..presses {
                let idx = rng.gen_range(0..n * n);
                board.toggle_index(idx);
            }
            if let Some(path) = out {
                save_map(path, &board)?;
            } else {
                print!("{}", mole_core::io::format_map(&board));
            }
        }
        Command::Export { map, out } => {
            let board = load_map(map)?;
            save_map(out, &board)?;
        }
    }
    Ok(())
}
