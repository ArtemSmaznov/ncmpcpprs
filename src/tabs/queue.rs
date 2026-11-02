//! This module defines the currently loaded queue/playlist tab - the main tab for the player.

use std::sync::mpsc;

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mpd::Song;
use ratatui::widgets::TableState;

use crate::events::{AppEvent, Event};

/// Queue tab events.
#[derive(Clone, Debug)]
pub(crate) enum QueueTabEvent {
    /// Play currently selected song.
    PlaySong(u32),
    SeekForward,
    SeekBackward,
    /// Remove currently selected song from queue.
    RemoveSongFromQueue(u32),
    DragUp(u32),
    DragDown(u32),
}

/// Current playing queue.
#[derive(Debug)]
pub(crate) struct QueueTab {
    current_song: Option<Song>,
    queue: Vec<Song>,
    events: mpsc::Sender<Event>,
    state: TableState,
}

impl Default for QueueTab {
    fn default() -> Self {
        let (sender, _) = mpsc::channel();
        Self {
            current_song: Default::default(),
            queue: Default::default(),
            events: sender,
            state: Default::default(),
        }
    }
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn _new(current: Option<&Song>, queue: &[Song], events: mpsc::Sender<Event>) -> Self {
        Self {
            current_song: current.cloned(),
            queue: queue.into(),
            events,
            state: Default::default(),
        }
    }

    /// Returns the current song or `None` if no song is loaded.
    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    /// Returns the current queue of [`Song`]s.
    pub fn queue(&self) -> &[Song] {
        &self.queue
    }

    /// Returns the position of the currently selected [`Song`].
    pub fn selected(&self) -> Option<usize> {
        self.state.selected()
    }

    /// Returns the [`TableState`] for the [`QueueTab`].
    pub fn state(&self) -> TableState {
        self.state
    }

    /// Sets the current [`Song`] in the queue.
    pub fn set_current(&mut self, current: Option<&Song>) {
        self.current_song = current.cloned();
    }

    /// Sets the current queue of [`Songs`].
    pub fn set_queue(&mut self, queue: &[Song]) {
        self.queue = queue.into();
    }

    /// Play currently selected [`Song`].
    fn play(&mut self) -> Result<()> {
        match self.selected() {
            Some(position) if position > 0 => {
                let event = QueueTabEvent::PlaySong(position as u32);
                self.send_queue_event(event)
            }
            _ => Ok(()),
        }
    }

    /// Remove currently selected [`Song`] from queue.
    fn remove(&mut self) -> Result<()> {
        match self.selected() {
            Some(position) => {
                let event = QueueTabEvent::RemoveSongFromQueue(position as u32);
                self.send_queue_event(event)
            }
            _ => Ok(()),
        }
    }

    /// Rewind the current [`Song`].
    fn seek_backward(&mut self) -> Result<()> {
        self.send_queue_event(QueueTabEvent::SeekBackward)
    }

    /// Fast-forward the current [`Song`].
    fn seek_forward(&mut self) -> Result<()> {
        self.send_queue_event(QueueTabEvent::SeekForward)
    }

    /// Move the selected [`Song`] up in the queue.
    fn drag_up(&mut self) -> Result<()> {
        if let Some(position) = self.selected() {
            let event = QueueTabEvent::DragUp(position as u32);
            self.send_queue_event(event)?;
            self.prev();
        }
        Ok(())
    }

    /// Move the selected [`Song`] down in the queue.
    fn drag_down(&mut self) -> Result<()> {
        if let Some(position) = self.selected() {
            let event = QueueTabEvent::DragDown(position as u32);
            self.send_queue_event(event)?;
            self.next();
        }
        Ok(())
    }

    /// Jump to current track in the queue.
    fn jump_to_current(&mut self) {
        let position = match &self.current_song {
            Some(song) => song.place.map(|place| place.pos as usize),
            None => None,
        };
        self.state.select(position)
    }

    /// Select previous track in the queue.
    // FIXME handle offset as well to avoid the table keeping the selected track
    // at the bottom.
    fn prev(&mut self) {
        match self.state.selected() {
            Some(_) => self.state.select_previous(),
            None => {
                self.jump_to_current();
                self.state.select_previous();
            }
        };
    }

    /// Select next track in the queue.
    fn next(&mut self) {
        match self.state.selected() {
            Some(position) => {
                if position < self.queue.len().saturating_sub(1) {
                    self.state.select_next();
                }
            }
            None => {
                self.jump_to_current();
                self.state.select_next();
            }
        };
    }

    /// Jump to previous [`Album`] in the queue.
    fn prev_album(&mut self) {
        if let Some(current_position) = &self.selected() {
            let default = (String::new(), String::new());
            let song = &self.queue[*current_position];
            let (_, current_album) = song
                .tags
                .iter()
                .find(|(key, _)| key == "Album")
                .unwrap_or(&default);

            let song = self.queue.iter().rev().find(|song| {
                let (_, album) = song
                    .tags
                    .iter()
                    .find(|(key, _)| key == "Album")
                    .unwrap_or(&default);

                let position = song
                    .place
                    .expect("checked song does not have a place in queue")
                    .pos;

                position < *current_position as u32 && album != current_album || position == 0
            });

            if let Some(song) = song {
                let position = song.place.map(|place| place.pos as usize);
                self.state.select(position)
            };
        }
    }

    /// Jump to next [`Album`] in the queue.
    fn next_album(&mut self) {
        if let Some(current_position) = &self.selected() {
            let default = (String::new(), String::new());
            let song = &self.queue[*current_position];
            let (_, current_album) = song
                .tags
                .iter()
                .find(|(key, _)| key == "Album")
                .unwrap_or(&default);

            let song = self.queue.iter().find(|song| {
                let (_, album) = song
                    .tags
                    .iter()
                    .find(|(key, _)| key == "Album")
                    .unwrap_or(&default);

                let position = song
                    .place
                    .expect("checked song does not have a place in queue")
                    .pos;

                position > *current_position as u32 && album != current_album
            });

            if let Some(song) = song {
                let position = song.place.map(|place| place.pos as usize);
                self.state.select(position)
            };
        }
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
}

impl QueueTab {
    /// Sets the producer for the global [`EventHandler`].
    pub fn add_event_sender(&mut self, events: mpsc::Sender<Event>) {
        self.events = events;
    }

    /// Queue a queue event to be sent to the event receiver.
    fn send_queue_event(&self, event: QueueTabEvent) -> Result<()> {
        let event = AppEvent::Queue(event);
        self.events.send(Event::App(event))?;
        Ok(())
    }

    /// Handles the key events and updates the state of [`QueueTab`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        let modifiers = key_event.modifiers;
        match key_event.code {
            KeyCode::Char('j') if modifiers.contains(KeyModifiers::CONTROL) => self.drag_down()?,
            KeyCode::Char('k') if modifiers.contains(KeyModifiers::CONTROL) => self.drag_up()?,
            // navigation
            KeyCode::Char('g') | KeyCode::Home => self.first(),
            KeyCode::Char('G') | KeyCode::End => self.last(),
            KeyCode::Char('h') | KeyCode::Left => self.seek_backward()?,
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.prev(),
            KeyCode::Char('l') | KeyCode::Right => self.seek_forward()?,
            KeyCode::Char('o') | KeyCode::Char('.') => self.jump_to_current(),
            KeyCode::Char('[') => self.prev_album(),
            KeyCode::Char(']') => self.next_album(),
            // actions
            KeyCode::Enter => self.play()?,
            KeyCode::Char('d') | KeyCode::Delete => self.remove()?,
            _ => {}
        }
        Ok(())
    }
}
