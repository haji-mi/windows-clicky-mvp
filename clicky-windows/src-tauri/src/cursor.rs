use enigo::{Coordinate, Enigo, Mouse, Settings};

use crate::models::CursorPoint;

#[derive(Debug)]
pub enum CursorError {
    EnigoInit(String),
    Move(String),
}

impl std::fmt::Display for CursorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EnigoInit(message) => write!(f, "cursor init failed: {message}"),
            Self::Move(message) => write!(f, "cursor move failed: {message}"),
        }
    }
}

pub fn move_cursor_to(point: &CursorPoint) -> Result<(), CursorError> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|error| CursorError::EnigoInit(error.to_string()))?;

    enigo
        .move_mouse(point.x, point.y, Coordinate::Abs)
        .map_err(|error| CursorError::Move(error.to_string()))
}
