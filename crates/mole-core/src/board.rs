use crate::bitset::BitSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    pub x: usize,
    pub y: usize,
}

impl Pos {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    n: usize,
    cells: BitSet,
}

impl Board {
    pub fn new(n: usize) -> Self {
        assert!(n > 0, "board size must be > 0");
        Self {
            n,
            cells: BitSet::new(n * n),
        }
    }

    pub fn from_indices(n: usize, indices: &[usize]) -> Result<Self, String> {
        let mut board = Self::new(n);
        for &idx in indices {
            if idx >= n * n {
                return Err(format!("index {idx} out of bounds for {n}x{n} board"));
            }
            board.cells.set(idx, true);
        }
        Ok(board)
    }

    pub fn n(&self) -> usize {
        self.n
    }

    pub fn is_solved(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn cells(&self) -> &BitSet {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut BitSet {
        &mut self.cells
    }

    pub fn idx(&self, x: usize, y: usize) -> usize {
        debug_assert!(x < self.n && y < self.n);
        y * self.n + x
    }

    pub fn pos(&self, idx: usize) -> Pos {
        Pos {
            x: idx % self.n,
            y: idx / self.n,
        }
    }

    pub fn has_mole(&self, x: usize, y: usize) -> bool {
        self.cells.get(self.idx(x, y))
    }

    pub fn set_mole(&mut self, x: usize, y: usize, value: bool) {
        let idx = self.idx(x, y);
        self.cells.set(idx, value);
    }

    pub fn mole_indices(&self) -> Vec<usize> {
        self.cells.iter_ones().collect()
    }

    pub fn toggle(&mut self, x: usize, y: usize) {
        assert!(x < self.n && y < self.n, "position out of bounds");
        let n = self.n as isize;
        let (x, y) = (x as isize, y as isize);
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let nx = x + dx;
            let ny = y + dy;
            if nx >= 0 && ny >= 0 && nx < n && ny < n {
                let idx = (ny as usize) * self.n + (nx as usize);
                self.cells.toggle(idx);
            }
        }
    }

    pub fn toggle_index(&mut self, idx: usize) {
        let p = self.pos(idx);
        self.toggle(p.x, p.y);
    }

    pub fn apply_presses<I: IntoIterator<Item = usize>>(&mut self, presses: I) {
        for idx in presses {
            self.toggle_index(idx);
        }
    }

    pub fn display(&self) -> String {
        let mut out = String::new();
        for y in 0..self.n {
            for x in 0..self.n {
                out.push(if self.has_mole(x, y) { 'O' } else { '.' });
                if x + 1 < self.n {
                    out.push(' ');
                }
            }
            if y + 1 < self.n {
                out.push('\n');
            }
        }
        out
    }
}
