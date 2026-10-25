use mpd::Song;

/// Current playing queue.
#[derive(Debug, Default)]
pub(crate) struct QueueTab {
    current: Option<Song>,
    queue: Vec<Song>,
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn new(current: Option<&Song>, queue: &[Song]) -> Self {
        Self {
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
