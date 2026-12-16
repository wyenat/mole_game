mod gauss;
mod lights_out;
mod policy;

pub use lights_out::{solve, solve_with_options};
pub use policy::{Solution, SolveMode, SolveOptions, SolveResult};

#[cfg(test)]
mod tests;
