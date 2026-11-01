//! This module defines the currently loaded queue/playlist tab - the main tab for the player.

use std::sync::mpsc;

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
            Some(_) => self.state.select_previous(),
            None => {
                self.jump_to_current();
                self.state.select_previous();
            }
        };
    }

    /// Select next track in the queue.
    pub fn next(&mut self) {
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

    pub fn drag_down(&mut self) -> color_eyre::Result<()> {
        if let Some(position) = self.selected() {
            let event = QueueTabEvent::DragDown(position as u32);
            self.send_queue_event(event)?;
            self.next();
        }
        Ok(())
    }

    pub fn drag_up(&mut self) -> color_eyre::Result<()> {
        if let Some(position) = self.selected() {
            let event = QueueTabEvent::DragUp(position as u32);
            self.send_queue_event(event)?;
            self.prev();
        }
        Ok(())
    }

    pub fn play(&mut self) -> color_eyre::Result<()> {
        match self.selected() {
            Some(position) if position > 0 => {
                let event = QueueTabEvent::PlaySong(position as u32);
                self.send_queue_event(event)
            }
            _ => Ok(()),
        }
    }

    pub fn remove(&mut self) -> color_eyre::Result<()> {
        match self.selected() {
            Some(position) => {
                let event = QueueTabEvent::RemoveSongFromQueue(position as u32);
                self.send_queue_event(event)
            }
            _ => Ok(()),
        }
    }

    pub fn seek_backward(&mut self) -> color_eyre::Result<()> {
        self.send_queue_event(QueueTabEvent::SeekBackward)
    }

    pub fn seek_forward(&mut self) -> color_eyre::Result<()> {
        self.send_queue_event(QueueTabEvent::SeekForward)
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
        self.events = events;
    }

    /// Queue a queue event to be sent to the event receiver.
    fn send_queue_event(&self, event: QueueTabEvent) -> color_eyre::Result<()> {
        let event = AppEvent::Queue(event);
        self.events.send(Event::App(event))?;
        Ok(())
    }

    /// Handles the key events and updates the state of [`QueueTab`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        let modifiers = key_event.modifiers;
        match key_event.code {
            KeyCode::Char('j') if modifiers.contains(KeyModifiers::CONTROL) => self.drag_down()?,
            KeyCode::Char('k') if modifiers.contains(KeyModifiers::CONTROL) => self.drag_up()?,
            // navigation
            KeyCode::Char('o') | KeyCode::Char('.') => self.jump_to_current(),
            KeyCode::Char('h') | KeyCode::Left => self.seek_backward()?,
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.prev(),
            KeyCode::Char('l') | KeyCode::Right => self.seek_forward()?,
            KeyCode::Char('g') | KeyCode::Home => self.first(),
            KeyCode::Char('G') | KeyCode::End => self.last(),
            // actions
            KeyCode::Enter => self.play()?,
            KeyCode::Char('d') | KeyCode::Delete => self.remove()?,
            _ => {}
        }
        Ok(())
    }
}
