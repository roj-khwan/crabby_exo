#[derive(PartialEq, Copy, Clone)]
pub struct Vector2Int {
    pub x: i32,
    pub y: i32,
}

impl Vector2Int {
    pub fn new(x_: i32, y_: i32) -> Self {
        Vector2Int {
            x: x_,
            y: y_,
        }
    }
}
