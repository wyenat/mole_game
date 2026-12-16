# mole_game

## About

The goal of this game is to click on moles ![](<./images/mole32.png>) to make them disappear.
However, when you click on one, her neighbors change their state. (mix of curiosity and fear, however I'm not mole expert)

It also has some features to help you, such as generating the tree of all state visited, generating a solution if you can't do it by yourself (very likely), allow you to rewind your actions, rewind your rewing...

## Requirements (Python implementation)

python3
python3-tkinter

## How to run (Python implementation)

Execute `main.py`, or `python3 main.py`

Should look like ![](<./images/screenshot4x4.png>)

## Help
You will find more help about the project by clicking `Help` in the Graphical Interface, or by checking the doc/ repository.

---

# Rust rewrite

A Rust implementation is available in this repository as a Cargo workspace.

## Build & Run

```bash
cargo build --release
cargo test
cargo bench
```

CLI examples:

```bash
./target/release/mole-cli show --map maps/map_4x4.map
./target/release/mole-cli solve --map maps/map_1x1.map
./target/release/mole-cli solve --map /tmp/board.map --mode optimal
./target/release/mole-cli autoplay --map /tmp/board.map
./target/release/mole-cli generate --n 10 --presses 15 --seed 42 --out /tmp/board.map
```

## Solver

The Python original explores the state graph with a Bellman-style search, which becomes
exponential in `2^(N^2)`. The Rust solver models presses as variables over GF(2):

```
A x = b  (mod 2)
x_i = 1 if cell i is pressed
b_i = whether cell i starts with a mole
```

Gaussian elimination with bitset rows is used to determine solvability and produce a
particular solution. The nullspace gives equivalent press patterns. When the nullity is
small (configurable via `SolveOptions`), Gray-code enumeration finds a minimum-press
solution; otherwise `Fast`/`Auto` modes return a valid solution with greedy improvement.

`AiSolver` wraps this into `solve()`, `hint()`, and `autoplay()`.

## Map format

Compatible with the original `.map` files:

```
N
i0 i1 i2 ...
```

The second line contains zero-based row-major mole indices.

## Workspace

- `crates/mole-core` — board, bitset, map IO, history, GF(2) solver, AI policy
- `crates/mole-cli` — clap CLI

## Current scope

Core + CLI are implemented. GUI parity is tracked separately and is not yet implemented.
