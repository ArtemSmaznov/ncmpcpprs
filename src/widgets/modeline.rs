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

    /// Returns the content [`Line`] of the [`Modeline`].
    pub fn line(&self) -> &Line<'a> {
        &self.line
    }
}

#[cfg(test)]
mod getters {
    use super::*;

    #[test]
    fn line() {
        let modeline = Modeline::from(Line::from("content"));
        assert_eq!(*modeline.line(), Line::from("content"))
    }
}
