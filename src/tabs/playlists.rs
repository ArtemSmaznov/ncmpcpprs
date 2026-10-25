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
    pub fn _new(playlists: &[Playlist]) -> Self {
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

    /// Select previous track in the queue.
    pub fn prev(&mut self) {
        let position = match self.state.selected() {
            Some(position) => position.saturating_sub(1),
            None => 0,
        };
        self.state.select(Some(position))
    }

    /// Select next track in the queue.
    pub fn next(&mut self) {
        let position = match self.state.selected() {
            Some(position) => position.saturating_add(1),
            None => 0,
        };
        self.state.select(Some(position))
    }

    pub fn set_playlists(&mut self, playlists: &[Playlist]) {
        self.playlists = playlists.into();
    }
}
