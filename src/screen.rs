#[derive(Default, Clone)]
pub struct Screen {
    pub w: usize,
    pub h: usize,
    pub x: usize,
    pub y: usize,
}

impl Screen {
    pub fn new(w: usize, h: usize, x: usize, y: usize) -> Self {
        Self { w, h, x, y }
    }
}
