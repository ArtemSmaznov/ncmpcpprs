use mpd::Song;

use super::Pane;

/// Player info separator with queue info.
#[derive(Debug, Default)]
pub(crate) struct QueuePane {
    key: char,
    name: String,
    queue: Vec<Song>,
}

impl QueuePane {
    /// Constructs a new instance of [`QueuePane`].
    pub fn new(queue: &[Song]) -> Self {
        Self {
            key: '1',
            name: "Queue".into(),
            queue: queue.into(),
        }
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}

impl Pane for &QueuePane {
    fn key(&self) -> char {
        self.key
    }

    fn name(&self) -> &str {
        &self.name
    }
}
