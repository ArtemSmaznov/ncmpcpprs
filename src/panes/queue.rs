use mpd::Song;

/// Player info separator with queue info.
#[derive(Debug, Default)]
pub(crate) struct QueuePane {
    queue: Vec<Song>,
}

impl QueuePane {
    /// Constructs a new instance of [`QueuePane`].
    pub fn new(queue: &[Song]) -> Self {
        Self {
            queue: queue.to_vec(),
        }
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}
