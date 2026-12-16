use crate::bitset::BitSet;

#[derive(Clone, Debug)]
pub struct AugmentedMatrix {
    n: usize,
    rows: Vec<BitSet>, // n bits for A + 1 bit for b at position n
}

impl AugmentedMatrix {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            rows: (0..n).map(|_| BitSet::new(n + 1)).collect(),
        }
    }

    pub fn set_a(&mut self, row: usize, col: usize, value: bool) {
        self.rows[row].set(col, value);
    }

    pub fn set_b(&mut self, row: usize, value: bool) {
        self.rows[row].set(self.n, value);
    }

    fn swap(&mut self, i: usize, j: usize) {
        if i != j {
            self.rows.swap(i, j);
        }
    }

    pub fn eliminate(&mut self) -> Elimination {
        let n = self.n;
        let mut pivot_col_for_row = vec![None; n];
        let mut pivot_row_for_col = vec![None; n];
        let mut rank = 0usize;
        let mut row = 0usize;

        for (col, slot) in pivot_row_for_col.iter_mut().enumerate().take(n) {
            let mut pivot = None;
            for (r, bits) in self.rows.iter().enumerate().take(n).skip(row) {
                if bits.get(col) {
                    pivot = Some(r);
                    break;
                }
            }
            let Some(pivot_row) = pivot else {
                continue;
            };
            self.swap(row, pivot_row);
            let pivot_bits = self.rows[row].clone();
            for (r, bits) in self.rows.iter_mut().enumerate().take(n) {
                if r != row && bits.get(col) {
                    bits.xor_with(&pivot_bits);
                }
            }
            pivot_col_for_row[row] = Some(col);
            *slot = Some(row);
            rank += 1;
            row += 1;
            if row == n {
                break;
            }
        }

        for bits in self.rows.iter().take(n).skip(rank) {
            let any_a = (0..n).any(|c| bits.get(c));
            if !any_a && bits.get(n) {
                return Elimination {
                    consistent: false,
                    pivot_col_for_row,
                    pivot_row_for_col,
                };
            }
        }

        Elimination {
            consistent: true,
            pivot_col_for_row,
            pivot_row_for_col,
        }
    }

    pub fn particular_solution(&self, elim: &Elimination) -> Option<BitSet> {
        if !elim.consistent {
            return None;
        }
        let mut x = BitSet::new(self.n);
        for (row, &col) in elim.pivot_col_for_row.iter().enumerate() {
            if let Some(col) = col {
                if self.rows[row].get(self.n) {
                    x.set(col, true);
                }
            }
        }
        Some(x)
    }

    pub fn nullspace_basis(&self, elim: &Elimination) -> Vec<BitSet> {
        let n = self.n;
        let mut basis = Vec::new();
        for (free, pivot) in elim.pivot_row_for_col.iter().enumerate().take(n) {
            if pivot.is_some() {
                continue;
            }
            let mut v = BitSet::new(n);
            v.set(free, true);
            for (row, &pivot_col) in elim.pivot_col_for_row.iter().enumerate() {
                if let Some(pivot_col) = pivot_col {
                    if self.rows[row].get(free) {
                        v.set(pivot_col, true);
                    }
                }
            }
            basis.push(v);
        }
        basis
    }
}

#[derive(Clone, Debug)]
pub struct Elimination {
    pub consistent: bool,
    pub pivot_col_for_row: Vec<Option<usize>>,
    pub pivot_row_for_col: Vec<Option<usize>>,
}
