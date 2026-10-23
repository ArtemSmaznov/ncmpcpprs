use playlists::PlaylistsPane;
use queue::QueuePane;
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

#[derive(Debug)]
pub(crate) enum Pane {
    Queue(QueuePane),
    Playlists(PlaylistsPane),
}

impl Default for Pane {
    fn default() -> Self {
        Self::Queue(Default::default())
    }
}
