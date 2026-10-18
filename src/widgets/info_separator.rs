use mpd::Song;

/// Player info separator with queue info.
#[derive(Debug, Default)]
pub(crate) struct PlayerQueueInfo {
    queue: Vec<Song>,
}

impl PlayerQueueInfo {
    /// Constructs a new instance of [`PlayerQueueInfo`].
    pub fn new(queue: &[Song]) -> Self {
        Self {
            queue: queue.to_vec(),
        }
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}
