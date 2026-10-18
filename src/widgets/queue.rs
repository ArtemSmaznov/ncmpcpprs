use mpd::Song;

/// Player info separator with queue info.
#[derive(Debug, Default)]
pub(crate) struct PlayerQueue {
    queue: Vec<Song>,
}

impl PlayerQueue {
    /// Constructs a new instance of [`PlayerQueue`].
    pub fn new(queue: &[Song]) -> Self {
        Self {
            queue: queue.to_vec(),
        }
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}
