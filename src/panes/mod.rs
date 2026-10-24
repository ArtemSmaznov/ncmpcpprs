use ratatui::widgets::Widget;

pub(crate) mod playlists;
pub(crate) mod queue;

pub(crate) trait PlayerPane: Widget {
    fn key(&self) -> char {
        '1'
    }

    fn name(&self) -> &str {
        "Pane"
    }
}
