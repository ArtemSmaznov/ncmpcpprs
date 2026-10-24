use mpd::Playlist;

use super::PlayerTab;

/// Playlists editor
#[derive(Debug, Default)]
pub(crate) struct PlaylistsTab {
    key: char,
    name: String,
    playlists: Vec<Playlist>,
}

impl PlaylistsTab {
    /// Constructs a new instance of [`PlaylistsTab`].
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

impl PlayerTab for &PlaylistsTab {
    fn key(&self) -> char {
        self.key
    }

    fn name(&self) -> &str {
        &self.name
    }
}
