use mpd::Playlist;
use ratatui::widgets::ListState;

/// Playlists editor
#[derive(Debug, Default)]
pub(crate) struct PlaylistsTab {
    playlists: Vec<Playlist>,
    state: ListState,
}

impl PlaylistsTab {
    /// Constructs a new instance of [`PlaylistsTab`].
    pub fn new(playlists: &[Playlist]) -> Self {
        Self {
            playlists: playlists.into(),
            state: Default::default(),
        }
    }

    pub fn playlists(&self) -> &[Playlist] {
        &self.playlists
    }

    pub fn state(&self) -> ListState {
        self.state
    }
}
