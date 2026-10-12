use mpd::{Song, Status};

/// Player header with song and playback info.
#[derive(Debug, Default)]
pub(crate) struct PlayerHeader {
    pub(crate) status: Status,
    pub(crate) current_song: Option<Song>,
}

impl PlayerHeader {
    /// Constructs a new instance of [`PlayerHeader`].
    pub fn new(status: Status, current_song: Option<Song>) -> Self {
        Self {
            status,
            current_song,
        }
    }

    /// Returns playback flags to display in the UI, e.g. `[rzscxU]`
    pub fn flags(&self) -> String {
        let off = '-';
        format!(
            "{}{}{}{}{}{}",
            if self.status.repeat { 'r' } else { off },
            if self.status.random { 'z' } else { off },
            if self.status.single { 's' } else { off },
            if self.status.consume { 'c' } else { off },
            if self.status.crossfade.is_some() {
                'x'
            } else {
                off
            },
            if self.status.updating_db.is_some() {
                'U'
            } else {
                off
            },
        )
    }
}
