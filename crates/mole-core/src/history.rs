use crate::board::Pos;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    undo_stack: Vec<Pos>,
    redo_stack: Vec<Pos>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, pos: Pos) {
        self.redo_stack.clear();
        self.undo_stack.push(pos);
    }

    pub fn undo(&mut self) -> Option<Pos> {
        let pos = self.undo_stack.pop()?;
        self.redo_stack.push(pos);
        Some(pos)
    }

    pub fn redo(&mut self) -> Option<Pos> {
        let pos = self.redo_stack.pop()?;
        self.undo_stack.push(pos);
        Some(pos)
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_stack(&self) -> &[Pos] {
        &self.undo_stack
    }
}
