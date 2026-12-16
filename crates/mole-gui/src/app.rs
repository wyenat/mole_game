use eframe::egui::{self, Color32, Vec2};
use mole_core::ai::AiSolver;
use mole_core::{Board, Pos, SolveMode, SolveOptions, SolveResult};
use rand::Rng;
use std::fmt::Write as _;
use std::sync::mpsc::{self, TryRecvError};
use std::thread;

const MAX_LOG_LINES: usize = 200;
const MAX_GRID_SIZE: usize = 128;

#[derive(Clone, Copy, Debug)]
enum SolveRequest {
    Solve,
    Hint,
    Autoplay,
}

#[derive(Clone, Copy)]
enum Action {
    Toggle(Pos),
    Set { pos: Pos, before: bool, after: bool },
}

struct PendingSolve {
    kind: SolveRequest,
    generation: u64,
    rx: mpsc::Receiver<SolveResult>,
}

pub struct MoleApp {
    board: Board,
    size_text: String,
    map_path: String,
    quick_edit: bool,
    mode: SolveMode,
    undo: Vec<Action>,
    redo: Vec<Action>,
    status: String,
    log: String,
    solution: Option<SolveResult>,
    hint: Option<Pos>,
    pending: Option<PendingSolve>,
    generation: u64,
}

impl Default for MoleApp {
    fn default() -> Self {
        Self::new()
    }
}

impl MoleApp {
    pub fn new() -> Self {
        let path = "maps/map_4x4.map";
        let (board, status) = match mole_core::io::load_map(path) {
            Ok(board) => (board, format!("Loaded {path}")),
            Err(err) => (
                Board::new(4),
                format!("Starting with an empty 4x4 board ({err})"),
            ),
        };
        let mut app = Self {
            board,
            size_text: "4".to_owned(),
            map_path: path.to_owned(),
            quick_edit: false,
            mode: SolveMode::Auto,
            undo: Vec::new(),
            redo: Vec::new(),
            status: String::new(),
            log: String::new(),
            solution: None,
            hint: None,
            pending: None,
            generation: 0,
        };
        app.set_status(status);
        app
    }

    fn bump_generation(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }

    fn log_line(&mut self, line: impl AsRef<str>) {
        let _ = writeln!(self.log, "> {}", line.as_ref());
        while self.log.lines().count() > MAX_LOG_LINES {
            if let Some(end) = self.log.find('\n') {
                self.log.drain(..=end);
            } else {
                break;
            }
        }
    }

    fn set_status(&mut self, message: impl Into<String>) {
        self.status = message.into();
        let line = self.status.clone();
        self.log_line(line);
    }

    fn replace_board(&mut self, board: Board, message: String) {
        self.board = board;
        self.undo.clear();
        self.redo.clear();
        self.solution = None;
        self.hint = None;
        self.bump_generation();
        self.set_status(message);
    }

    fn new_map(&mut self) {
        match self.size_text.trim().parse::<usize>() {
            Ok(n) if n > 0 && n <= MAX_GRID_SIZE => {
                let board = Board::new(n);
                self.size_text = n.to_string();
                self.replace_board(board, format!("New {n}x{n} board"));
            }
            Ok(0) => self.set_status("Size must be at least 1"),
            Ok(_) => self.set_status(format!("Size must be at most {MAX_GRID_SIZE}")),
            Err(_) => self.set_status("Size must be a whole number"),
        }
    }

    fn random_moles(&mut self) {
        let mut rng = rand::thread_rng();
        for y in 0..self.board.n() {
            for x in 0..self.board.n() {
                self.board.set_mole(x, y, rng.gen_bool(0.5));
            }
        }
        let n = self.board.n();
        self.undo.clear();
        self.redo.clear();
        self.solution = None;
        self.hint = None;
        self.bump_generation();
        self.set_status(format!("Randomized {n}x{n} board"));
    }

    fn import_map(&mut self) {
        match mole_core::io::load_map(&self.map_path) {
            Ok(board) => {
                let n = board.n();
                self.size_text = n.to_string();
                self.replace_board(board, format!("Imported {n}x{n} map"));
            }
            Err(err) => self.set_status(format!("Import failed: {err}")),
        }
    }

    fn export_map(&mut self) {
        match mole_core::io::save_map(&self.map_path, &self.board) {
            Ok(()) => self.set_status(format!("Exported {}", self.map_path)),
            Err(err) => self.set_status(format!("Export failed: {err}")),
        }
    }

    fn on_cell_clicked(&mut self, pos: Pos) {
        if self.pending.is_some() {
            self.set_status("Wait for the current solve to finish");
            return;
        }

        let before = self.board.has_mole(pos.x, pos.y);
        let message = if self.quick_edit {
            let after = !before;
            self.board.set_mole(pos.x, pos.y, after);
            self.undo.push(Action::Set { pos, before, after });
            format!("Set ({}, {}) to {}", pos.x, pos.y, after)
        } else {
            self.board.toggle(pos.x, pos.y);
            self.undo.push(Action::Toggle(pos));
            format!("Pressed ({}, {})", pos.x, pos.y)
        };

        self.redo.clear();
        self.solution = None;
        self.hint = None;
        self.bump_generation();
        self.set_status(if self.board.is_solved() {
            "Solved!".to_owned()
        } else {
            message
        });
    }

    fn undo_action(&mut self) {
        let Some(action) = self.undo.pop() else {
            self.set_status("Nothing to undo");
            return;
        };

        let message = match action {
            Action::Toggle(pos) => {
                self.board.toggle(pos.x, pos.y);
                format!("Undid press ({}, {})", pos.x, pos.y)
            }
            Action::Set { pos, before, .. } => {
                self.board.set_mole(pos.x, pos.y, before);
                format!("Undid set ({}, {})", pos.x, pos.y)
            }
        };
        self.redo.push(action);
        self.solution = None;
        self.hint = None;
        self.bump_generation();
        self.set_status(message);
    }

    fn redo_action(&mut self) {
        let Some(action) = self.redo.pop() else {
            self.set_status("Nothing to redo");
            return;
        };

        let message = match action {
            Action::Toggle(pos) => {
                self.board.toggle(pos.x, pos.y);
                format!("Redid press ({}, {})", pos.x, pos.y)
            }
            Action::Set { pos, after, .. } => {
                self.board.set_mole(pos.x, pos.y, after);
                format!("Redid set ({}, {})", pos.x, pos.y)
            }
        };
        self.undo.push(action);
        self.solution = None;
        self.hint = None;
        self.bump_generation();
        self.set_status(message);
    }

    fn start_solve(&mut self, kind: SolveRequest) {
        if self.pending.is_some() {
            self.set_status("A solve is already running");
            return;
        }
        if self.board.is_solved() {
            self.set_status("Board is already solved");
            return;
        }

        let solver = AiSolver::new(SolveOptions {
            mode: self.mode,
            max_nullity_enum: 22,
        });
        let board = self.board.clone();
        let generation = self.generation;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = solver.solve(&board);
            let _ = tx.send(result);
        });

        self.pending = Some(PendingSolve {
            kind,
            generation,
            rx,
        });
        self.set_status("Solving...");
    }

    fn poll_solve(&mut self, ctx: &egui::Context) {
        let received = match self.pending.as_ref() {
            Some(pending) => pending.rx.try_recv(),
            None => return,
        };

        match received {
            Ok(result) => {
                let Some(pending) = self.pending.take() else {
                    return;
                };
                if pending.generation != self.generation {
                    self.set_status("Solve result discarded because the board changed");
                } else {
                    self.handle_solve_result(pending.kind, result);
                }
                ctx.request_repaint();
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                self.set_status("Solver stopped unexpectedly");
            }
        }
    }

    fn handle_solve_result(&mut self, kind: SolveRequest, result: SolveResult) {
        match kind {
            SolveRequest::Solve => {
                match &result {
                    SolveResult::Solved(solution) => {
                        let quality = if solution.optimal { "optimal" } else { "valid" };
                        self.set_status(format!(
                            "Found a {quality} solution: {} presses, nullity {}",
                            solution.move_count, solution.nullity
                        ));
                    }
                    SolveResult::Unsolvable => self.set_status("Unsolvable"),
                }
                self.solution = Some(result);
            }
            SolveRequest::Hint => match &result {
                SolveResult::Solved(solution) => match solution.presses.first() {
                    Some(&idx) => {
                        let pos = self.board.pos(idx);
                        self.hint = Some(pos);
                        self.set_status(format!("Hint: press ({}, {})", pos.x, pos.y));
                    }
                    None => self.set_status("Board is already solved"),
                },
                SolveResult::Unsolvable => self.set_status("Unsolvable"),
            },
            SolveRequest::Autoplay => match result {
                SolveResult::Solved(solution) => {
                    let count = solution.move_count;
                    for idx in solution.presses.iter().copied() {
                        let pos = self.board.pos(idx);
                        self.board.toggle_index(idx);
                        self.undo.push(Action::Toggle(pos));
                    }
                    self.redo.clear();
                    self.hint = None;
                    self.solution = Some(SolveResult::Solved(solution));
                    self.bump_generation();
                    self.set_status(format!("Autoplay applied {count} presses"));
                }
                SolveResult::Unsolvable => self.set_status("Unsolvable"),
            },
        }
    }
}

impl eframe::App for MoleApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_solve(ui.ctx());

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Mole");
            ui.label("Click a cell to press it. M = mole, . = grass, ? = hint.");

            ui.horizontal(|ui| {
                ui.label("Size");
                ui.text_edit_singleline(&mut self.size_text);
                if ui.button("New").clicked() {
                    self.new_map();
                }
                ui.separator();
                ui.label("Map");
                ui.text_edit_singleline(&mut self.map_path);
                if ui.button("Import").clicked() {
                    self.import_map();
                }
                if ui.button("Export").clicked() {
                    self.export_map();
                }
            });

            ui.horizontal(|ui| {
                ui.checkbox(&mut self.quick_edit, "Quick edit");
                if ui.button("Random moles").clicked() {
                    self.random_moles();
                }
                if ui.button("Undo").clicked() {
                    self.undo_action();
                }
                if ui.button("Redo").clicked() {
                    self.redo_action();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Mode");
                egui::ComboBox::from_label("Solver")
                    .selected_text(format!("{:?}", self.mode))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.mode, SolveMode::Auto, "Auto");
                        ui.selectable_value(&mut self.mode, SolveMode::Fast, "Fast");
                        ui.selectable_value(&mut self.mode, SolveMode::Optimal, "Optimal");
                    });
                if ui.button("Solve").clicked() {
                    self.start_solve(SolveRequest::Solve);
                }
                if ui.button("Hint").clicked() {
                    self.start_solve(SolveRequest::Hint);
                }
                if ui.button("Autoplay").clicked() {
                    self.start_solve(SolveRequest::Autoplay);
                }
                if self.pending.is_some() {
                    ui.spinner();
                }
            });

            ui.separator();
            ui.label(&self.status);
            ui.separator();

            let n = self.board.n();
            let cell_size = match n {
                0..=4 => 48.0,
                5..=8 => 36.0,
                9..=12 => 28.0,
                13..=20 => 20.0,
                _ => 14.0,
            };
            let mut clicked = None;
            egui::Grid::new("mole-board").num_columns(n).show(ui, |ui| {
                for y in 0..n {
                    for x in 0..n {
                        let pos = Pos::new(x, y);
                        let has_mole = self.board.has_mole(x, y);
                        let is_hint = self.hint == Some(pos);
                        let text = if is_hint {
                            "?"
                        } else if has_mole {
                            "M"
                        } else {
                            "."
                        };
                        let fill = if is_hint {
                            Color32::from_rgb(225, 185, 70)
                        } else if has_mole {
                            Color32::from_rgb(90, 55, 35)
                        } else {
                            Color32::from_rgb(45, 110, 65)
                        };
                        let button = egui::Button::new(text).fill(fill);
                        if ui.add_sized(Vec2::splat(cell_size), button).clicked() {
                            clicked = Some(pos);
                        }
                    }
                    ui.end_row();
                }
            });
            if let Some(pos) = clicked {
                self.on_cell_clicked(pos);
            }

            if let Some(SolveResult::Solved(solution)) = &self.solution {
                let quality = if solution.optimal { "optimal" } else { "valid" };
                ui.label(format!(
                    "Solution: {} presses ({quality}, nullity {})",
                    solution.move_count, solution.nullity
                ));
                ui.horizontal_wrapped(|ui| {
                    for idx in &solution.presses {
                        let pos = self.board.pos(*idx);
                        ui.label(format!("({}, {})", pos.x, pos.y));
                    }
                });
            }

            ui.collapsing("Log", |ui| {
                egui::ScrollArea::vertical()
                    .max_height(140.0)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&self.log).monospace());
                    });
            });
        });
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Mole",
        options,
        Box::new(|_cc| Ok(Box::new(MoleApp::default()))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_undo_redo_restores_the_board() {
        let mut app = MoleApp::default();
        app.replace_board(Board::new(3), "test".to_owned());
        app.on_cell_clicked(Pos::new(1, 1));
        let pressed = app.board.clone();

        app.undo_action();
        assert!(app.board.is_solved());

        app.redo_action();
        assert_eq!(app.board, pressed);
    }

    #[test]
    fn quick_edit_undo_restores_the_previous_cell_state() {
        let mut app = MoleApp::default();
        app.replace_board(Board::new(2), "test".to_owned());
        app.quick_edit = true;
        app.on_cell_clicked(Pos::new(0, 0));
        assert!(app.board.has_mole(0, 0));

        app.undo_action();
        assert!(!app.board.has_mole(0, 0));

        app.redo_action();
        assert!(app.board.has_mole(0, 0));
    }

    #[test]
    fn new_map_resizes_and_clears_history() {
        let mut app = MoleApp::default();
        app.on_cell_clicked(Pos::new(0, 0));
        app.size_text = "5".to_owned();

        app.new_map();

        assert_eq!(app.board.n(), 5);
        assert!(app.undo.is_empty());
        assert!(app.redo.is_empty());
    }
}
