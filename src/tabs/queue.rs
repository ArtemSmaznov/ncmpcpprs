use std::sync::mpsc;

use crossterm::event::{KeyCode, KeyEvent};
use mpd::Song;
use ratatui::widgets::TableState;

use crate::events::{AppEvent, Event};

/// Current playing queue.
#[derive(Debug, Default)]
pub(crate) struct QueueTab {
    current_song: Option<Song>,
    queue: Vec<Song>,
    events: Option<mpsc::Sender<Event>>,
    state: TableState,
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn _new(current: Option<&Song>, queue: &[Song]) -> Self {
        Self {
            current_song: current.cloned(),
            queue: queue.into(),
            events: None,
            state: Default::default(),
        }
    }

    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    pub fn queue(&self) -> &[Song] {
        &self.queue
    }

    pub fn selected(&self) -> Option<usize> {
        self.state.selected()
    }

    pub fn state(&self) -> TableState {
        self.state
    }

    /// Select previous track in the queue.
    pub fn prev(&mut self) {
        match self.state.selected() {
            Some(position) => self.state.select(Some(position.saturating_sub(1))),
            None => {
                if let Some(song) = &self.current_song {
                    let position = song.place.map(|place| place.pos.saturating_sub(1) as usize);
                    self.state.select(position)
                }
            }
        };
    }

    /// Select next track in the queue.
    pub fn next(&mut self) {
        match self.state.selected() {
            Some(position) if position < self.queue.len().saturating_sub(1) => {
                self.state.select(Some(position.saturating_add(1)))
            }
            Some(position) => self.state.select(Some(position)),
            None => {
                if let Some(song) = &self.current_song {
                    let position = song.place.map(|place| place.pos.saturating_add(1) as usize);
                    self.state.select(position)
                }
            }
        };
    }

    /// Select first track in the queue.
    pub fn first(&mut self) {
        self.state.select_first();
    }

    /// Select last track in the queue.
    pub fn last(&mut self) {
        let position = self.queue.len().saturating_sub(1);
        self.state.select(Some(position));
        // TODO make sure the table is rendered at this point
        // self.state.select_last();
    }

    /// Jump to current track in the queue.
    pub fn jump_to_current(&mut self) {
        let position = match &self.current_song {
            Some(song) => song.place.map(|place| place.pos as usize),
            None => None,
        };
        self.state.select(position)
    }

    pub fn set_current(&mut self, current: Option<&Song>) {
        self.current_song = current.cloned();
    }

    pub fn set_queue(&mut self, queue: &[Song]) {
        self.queue = queue.into();
    }

    pub fn add_event_sender(&mut self, events: mpsc::Sender<Event>) {
        self.events = Some(events);
    }

    /// Handles the key events and updates the state of [`QueueTab`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            // navigation
            KeyCode::Char('o') | KeyCode::Char('.') => self.jump_to_current(),
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.prev(),
            KeyCode::Char('g') | KeyCode::Home => self.first(),
            KeyCode::Char('G') | KeyCode::End => self.last(),
            // actions
            KeyCode::Enter => {
                if let Some(position) = self.selected() && let Some(sender) = &self.events {
                    let event = AppEvent::Play(position as u32);
                    sender.send(Event::App(event))?
                }
            }
            _ => {}
        }
        Ok(())
    }
}
