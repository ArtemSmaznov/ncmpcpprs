use mpd::Song;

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
            name: String::from("Queue"),
            queue: queue.to_vec(),
        }
    }

    pub fn key(&self) -> char {
        self.key
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }
}
