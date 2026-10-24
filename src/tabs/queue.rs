use mpd::Song;

use super::PlayerTab;

/// Current playing queue.
#[derive(Debug, Default)]
pub(crate) struct QueueTab {
    key: char,
    name: String,
    current: Option<Song>,
    queue: Vec<Song>,
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn new(current: Option<&Song>, queue: &[Song]) -> Self {
        Self {
            key: '1',
            name: "Queue".into(),
            current: current.cloned(),
            queue: queue.into(),
        }
    }

    pub fn current(&self) -> Option<&Song> {
        self.current.as_ref()
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}

impl PlayerTab for &QueueTab {
    fn key(&self) -> char {
        self.key
    }

    fn name(&self) -> &str {
        &self.name
    }
}
