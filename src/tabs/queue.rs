use mpd::Song;
use ratatui::widgets::TableState;

/// Current playing queue.
#[derive(Debug, Default)]
pub(crate) struct QueueTab {
    current: Option<Song>,
    queue: Vec<Song>,
    state: TableState,
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn new(current: Option<&Song>, queue: &[Song]) -> Self {
        Self {
            current: current.cloned(),
            queue: queue.into(),
            state: Default::default(),
        }
    }

    pub fn current(&self) -> Option<&Song> {
        self.current.as_ref()
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }

    pub fn state(&self) -> TableState {
        self.state
    }
}
