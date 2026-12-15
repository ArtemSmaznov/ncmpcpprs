//! This module defines the user playlists tab for the player.

use std::sync::mpsc;

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use mpd::Playlist;
use ratatui::widgets::ListState;

use crate::events::Event;

/// Playlists editor
#[derive(Debug)]
pub(crate) struct PlaylistsTab {
    playlists: Vec<Playlist>,
    state: ListState,
    tracks_state: ListState,
    events: mpsc::Sender<Event>,
}

impl Default for PlaylistsTab {
    fn default() -> Self {
        let (sender, _) = mpsc::channel();
        Self {
            playlists: Default::default(),
            state: Default::default(),
            tracks_state: Default::default(),
            events: sender,
        }
    }
}

impl PlaylistsTab {
    /// Constructs a new instance of [`PlaylistsTab`].
    pub fn _new(playlists: &[Playlist], events: mpsc::Sender<Event>) -> Self {
        Self {
            playlists: playlists.into(),
            state: Default::default(),
            tracks_state: Default::default(),
            events,
        }
    }

    pub fn playlists(&self) -> &[Playlist] {
        &self.playlists
    }

    pub fn state(&self) -> ListState {
        self.state
    }

    pub fn tracks_state(&self) -> ListState {
        self.tracks_state
    }

    pub fn songs(&self) -> &[&str] {
        &["track 1", "track 2", "track 3"]
    }

    /// Select previous playlist in the queue.
    pub fn prev(&mut self) {
        let position = match self.state.selected() {
            Some(position) => position.saturating_sub(1),
            None => 0,
        };
        self.state.select(Some(position))
    }

    /// Select next playlist in the queue.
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

    /// Handles the key events and updates the state of [`PlaylistsTab`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match key_event.code {
            // navigation
            // KeyCode::Char('o') | KeyCode::Char('.') => self.jump_to_current(),
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.prev(),
            // KeyCode::Char('g') | KeyCode::Home => self.first(),
            // KeyCode::Char('G') | KeyCode::End => self.last(),
            // actions
            _ => {}
        }
        Ok(())
    }
}

impl PlaylistsTab {
    /// Sets the producer for the global [`EventHandler`].
    pub fn add_event_sender(&mut self, events: mpsc::Sender<Event>) {
        self.events = events;
    }
}
