use ratatui::style::Color;

/// A trait that abstracts the backend drawing target.
pub trait RenderTarget {
    /// Sets the character at the specified position.
    fn set_char(&mut self, x: u16, y: u16, ch: char);
    /// Sets the foreground color at the specified position.
    fn set_fg(&mut self, x: u16, y: u16, color: Color);
    /// Gets the size of the target.
    fn size(&self) -> (u16, u16);
}

/// Implementation of RenderTarget for ratatui::buffer::Buffer.
pub struct RatatuiTarget<'a> {
    pub buffer: &'a mut ratatui::buffer::Buffer,
    pub area: ratatui::layout::Rect,
}

impl<'a> RatatuiTarget<'a> {
    pub fn new(buffer: &'a mut ratatui::buffer::Buffer, area: ratatui::layout::Rect) -> Self {
        Self { buffer, area }
    }
}

impl<'a> RenderTarget for RatatuiTarget<'a> {
    fn set_char(&mut self, x: u16, y: u16, ch: char) {
        if x < self.area.width && y < self.area.height {
             self.buffer.get_mut(self.area.x + x, self.area.y + y).set_char(ch);
        }
    }

    fn set_fg(&mut self, x: u16, y: u16, color: Color) {
        if x < self.area.width && y < self.area.height {
             self.buffer.get_mut(self.area.x + x, self.area.y + y).set_fg(color);
        }
    }

    fn size(&self) -> (u16, u16) {
        (self.area.width, self.area.height)
    }
}
