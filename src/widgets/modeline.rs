use ratatui::text::Line;

/// A padded [`Line`] acting as a modeline for player [`Tabs`]s.
#[derive(Debug, Default)]
pub(crate) struct Modeline<'a> {
    line: Line<'a>,
}

impl<'a> Modeline<'a> {
    /// Constructs a new instance of [`Modeline`].
    pub fn from(line: Line<'a>) -> Self {
        Self { line }
    }

    /// Returns the content of the [`Modeline`].
    pub fn line(&self) -> &Line<'a> {
        &self.line
    }
}
