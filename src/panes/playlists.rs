use mpd::Playlist;

use super::Pane;

/// Player info separator with playlists info.
#[derive(Debug, Default)]
pub(crate) struct PlaylistsPane {
    key: char,
    name: String,
    playlists: Vec<Playlist>,
}

impl PlaylistsPane {
    /// Constructs a new instance of [`PlaylistsPane`].
    pub fn new(playlists: &[Playlist]) -> Self {
        Self {
            key: '5',
            name: "Playlists".into(),
            playlists: playlists.into(),
        }
    }

    pub fn playlists(&self) -> &[Playlist] {
        &self.playlists
    }
}

impl Pane for &PlaylistsPane {
    fn key(&self) -> char {
        self.key
    }

    fn name(&self) -> &str {
        &self.name
    }
}
