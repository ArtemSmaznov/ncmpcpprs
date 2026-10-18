use mpd::Song;

/// [`Song`] info view.
#[derive(Debug, Default)]
pub(crate) struct SongInfo {
    song: Song,
}

impl SongInfo {
    pub fn _new(song: &Song) -> Self {
        Self {
            song: song.to_owned(),
        }
    }

    pub fn song(&self) -> &Song {
        &self.song
    }
}
