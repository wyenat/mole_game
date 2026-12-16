use crate::board::Board;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MapError {
    #[error("failed to read map: {0}")]
    Read(#[from] std::io::Error),
    #[error("map file is empty")]
    Empty,
    #[error("invalid board size: {0}")]
    InvalidSize(String),
    #[error("invalid mole index: {0}")]
    InvalidIndex(String),
    #[error("{0}")]
    InvalidBoard(String),
}

pub fn parse_map(input: &str) -> Result<Board, MapError> {
    let mut lines = input.lines();
    let size_line = lines.next().ok_or(MapError::Empty)?.trim();
    let n: usize = size_line
        .parse()
        .map_err(|_| MapError::InvalidSize(size_line.to_string()))?;
    if n == 0 {
        return Err(MapError::InvalidSize("0".to_string()));
    }
    let mut indices = Vec::new();
    if let Some(moles_line) = lines.next() {
        for token in moles_line.split_whitespace() {
            let idx: usize = token
                .parse()
                .map_err(|_| MapError::InvalidIndex(token.to_string()))?;
            indices.push(idx);
        }
    }
    Board::from_indices(n, &indices).map_err(MapError::InvalidBoard)
}

pub fn format_map(board: &Board) -> String {
    let mut out = format!("{}\n", board.n());
    let indices = board.mole_indices();
    for idx in &indices {
        out.push_str(&idx.to_string());
        out.push(' ');
    }
    out
}

pub fn load_map(path: impl AsRef<Path>) -> Result<Board, MapError> {
    let content = fs::read_to_string(path)?;
    parse_map(&content)
}

pub fn save_map(path: impl AsRef<Path>, board: &Board) -> Result<(), MapError> {
    fs::write(path, format_map(board))?;
    Ok(())
}
