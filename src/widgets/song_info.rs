use mpd::Song;

/// [`Song`] info view.
#[derive(Debug, Default)]
pub(crate) struct SongInfo {
    song: Song,
}

impl SongInfo {
    /// Constructs a new instance of [`SongInfo`].
    pub fn _new(song: &Song) -> Self {
        Self {
            song: song.to_owned(),
        }
    }

    /// Returns the current [`Song`].
    pub fn song(&self) -> &Song {
        &self.song
    }
}
