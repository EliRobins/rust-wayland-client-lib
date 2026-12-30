use crate::color::Color;

#[derive(Hash, PartialEq, Eq, Debug)]
pub struct Pixels<'a> {
    buffer: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Pixels<'a> {
    pub const fn new(buffer: &'a mut [u32], width: usize, height: usize) -> Self {
        Self {
            buffer,
            width,
            height,
        }
    }
    
    pub const fn set(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = color.get();
        }
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }
}
