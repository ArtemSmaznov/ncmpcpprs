use mpd::Playlist;

/// Playlists editor
#[derive(Debug, Default)]
pub(crate) struct PlaylistsTab {
    playlists: Vec<Playlist>,
}

impl PlaylistsTab {
    /// Constructs a new instance of [`PlaylistsTab`].
    pub fn new(playlists: &[Playlist]) -> Self {
        Self {
            playlists: playlists.into(),
        }
    }

    pub fn playlists(&self) -> &[Playlist] {
        &self.playlists
    }
}
