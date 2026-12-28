//! This module defines the currently loaded queue/playlist tab - the main tab for the player.

use std::sync::mpsc;

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mpd::Song;
use ratatui::widgets::TableState;

use crate::events::{AppEvent, Event};

use super::Mode;

/// Queue tab events.
#[derive(Clone, Debug)]
pub(crate) enum QueueTabEvent {
    /// Play currently selected song.
    PlaySong(u32),
    SeekForward,
    SeekBackward,
    ClearQueue,
    /// Remove focused or selected [`Song`]s from queue.
    RemoveSongsFromQueue(Vec<usize>),
    DragUp(u32),
    DragUpSelection(Vec<usize>),
    DragDown(u32),
    DragDownSelection(Vec<usize>),
}

/// Current playing queue.
#[derive(Debug)]
pub(crate) struct QueueTab {
    current_song: Option<Song>,
    queue: Vec<Song>,
    selection: Vec<usize>,
    events: mpsc::Sender<Event>,
    state: TableState,
    mode: Mode,
}

impl Default for QueueTab {
    fn default() -> Self {
        let (sender, _) = mpsc::channel();
        Self {
            current_song: Default::default(),
            queue: Default::default(),
            selection: Vec::new(),
            events: sender,
            state: Default::default(),
            mode: Default::default(),
        }
    }
}

impl QueueTab {
    /// Constructs a new instance of [`QueueTab`].
    pub fn _new(current: Option<&Song>, queue: &[Song], events: mpsc::Sender<Event>) -> Self {
        Self {
            current_song: current.cloned(),
            queue: queue.into(),
            selection: Vec::new(),
            events,
            state: Default::default(),
            mode: Default::default(),
        }
    }

    /// Returns the currently playing [`Song`].
    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    /// Returns a list of [`Song`]s in the current queue.
    pub fn queue(&self) -> &[Song] {
        &self.queue
    }

    /// Returns the position of the [`Song`] under cursor.
    pub fn focused(&self) -> Option<usize> {
        self.state.selected()
    }

    /// Selects a given position in the queue.
    pub fn select(&mut self, index: usize) {
        if !self.selection.contains(&index) {
            self.selection.push(index);
        }
    }

    /// Selects focused position in the queue.
    pub fn select_focused(&mut self) {
        if let Some(index) = self.focused() {
            self.select(index);
        }
    }

    /// Toggles selection of focused position in the queue.
    pub fn toggle_focused_selection(&mut self) {
        if let Some(focus) = self.focused() {
            match self.selection.contains(&focus) {
                true => self.deselect_focused(),
                false => self.select_focused(),
            }
        }
    }

    /// Toggles selection of current position and moves focus to next track in the queue.
    pub fn toggle_select_next(&mut self) {
        self.toggle_focused_selection();
        self.next();
    }

    /// Toggles selection of current position and moves focus to previous track in the queue.
    pub fn toggle_select_prev(&mut self) {
        self.toggle_focused_selection();
        self.prev();
    }

    /// Selects the [`Album`] around cursor position.
    pub fn select_album(&mut self) {
        if let Some(current_position) = &self.focused() {
            let default = (String::new(), String::new());
            let song = &self.queue[*current_position];
            let (_, current_album) = song
                .tags
                .iter()
                .find(|(key, _)| key == "Album")
                .unwrap_or(&default);

            let mut new_selection: Vec<usize> = Vec::new();

            if let Some(index) = self.focused() {
                for index in (0..index).rev() {
                    if let Some(song) = self.queue.get(index) {
                        let (_, album) = song
                            .tags
                            .iter()
                            .find(|(key, _)| key == "Album")
                            .unwrap_or(&default);

                        match album == current_album {
                            true => new_selection.push(index),
                            false => break,
                        }
                    }
                }
                for index in index..self.queue.len() {
                    if let Some(song) = self.queue.get(index) {
                        let (_, album) = song
                            .tags
                            .iter()
                            .find(|(key, _)| key == "Album")
                            .unwrap_or(&default);

                        match album == current_album {
                            true => new_selection.push(index),
                            false => break,
                        }
                    }
                }
            }

            for index in new_selection {
                self.select(index);
            }
        }
    }

    /// Selects the whole queue.
    pub fn select_all(&mut self) {
        self.selection = (0..self.queue.len()).collect();
    }

    /// Deselects a given position in the queue.
    pub fn deselect(&mut self, index: usize) {
        if let Some(i) = self.selection.iter().position(|p| *p == index) {
            self.selection.swap_remove(i);
        }
    }

    /// Deselects focused position in the queue.
    pub fn deselect_focused(&mut self) {
        if let Some(index) = self.focused() {
            self.deselect(index);
        }
    }

    /// Clears selection.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// Reverses selection.
    pub fn reverse_selection(&mut self) {
        for index in 0..self.queue.len() {
            match self.selection.contains(&index) {
                true => self.deselect(index),
                false => self.select(index),
            }
        }
    }

    /// Returns a list of selected positions.
    pub fn selection(&self) -> &[usize] {
        &self.selection
    }

    /// Checks if a given position in the queue is selected.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.contains(&index)
    }

    /// Returns the [`TableState`] for the [`QueueTab`].
    pub fn table_state(&self) -> TableState {
        self.state
    }

    /// Returns currently active [`Mode`].
    pub fn _mode(&self) -> Mode {
        self.mode
    }

    /// Enters a given [`Mode`].
    pub fn enter_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Resets [`Mode`] back to default.
    pub fn reset_mode(&mut self) {
        self.mode = Mode::default();
    }

    /// Sets the current [`Song`] in the queue.
    pub fn set_current(&mut self, current: Option<&Song>) {
        self.current_song = current.cloned();
    }

    /// Loads a list of [`Songs`] to the current queue.
    pub fn load_queue(&mut self, queue: &[Song]) {
        self.queue = queue.into();
        if self.state.selected().is_none() {
            self.jump_to_current()
        }
    }

    /// Plays [`Song`] under cursor.
    fn play(&mut self) -> Result<()> {
        match self.focused() {
            Some(position) if position > 0 => {
                let event = QueueTabEvent::PlaySong(position as u32);
                self.send_queue_event(event)
            }
            _ => Ok(()),
        }
    }

    /// Removes selected [`Song`]s from queue.
    fn remove(&mut self) -> Result<()> {
        match self.selection.is_empty() {
            true => {
                if let Some(position) = self.focused() {
                    let event = QueueTabEvent::RemoveSongsFromQueue([position].to_vec());
                    self.send_queue_event(event)?;
                }
                Ok(())
            }
            false => {
                let event = QueueTabEvent::RemoveSongsFromQueue(self.selection.clone());
                self.clear_selection();
                self.send_queue_event(event)?;
                Ok(())
            }
        }
    }

    /// Clears the current playing queue.
    fn clear_queue(&mut self) -> Result<()> {
        self.send_queue_event(QueueTabEvent::ClearQueue)
    }

    /// Rewinds the current [`Song`].
    fn seek_backward(&mut self) -> Result<()> {
        self.send_queue_event(QueueTabEvent::SeekBackward)
    }

    /// Fast-forwards the current [`Song`].
    fn seek_forward(&mut self) -> Result<()> {
        self.send_queue_event(QueueTabEvent::SeekForward)
    }

    /// Moves [`Song`]s up in the queue.
    fn drag_up(&mut self) -> Result<()> {
        match self.selection.is_empty() {
            true => {
                if let Some(index) = self.focused() {
                    let event = QueueTabEvent::DragUp(index as u32);
                    self.send_queue_event(event)?;
                    self.prev();
                }
                Ok(())
            }
            false => {
                let event = QueueTabEvent::DragUpSelection(self.selection.clone());
                self.send_queue_event(event)?;
                Ok(())
            }
        }
    }

    /// Moves [`Song`]s down in the queue.
    fn drag_down(&mut self) -> Result<()> {
        match self.selection.is_empty() {
            true => {
                if let Some(index) = self.focused() {
                    let event = QueueTabEvent::DragDown(index as u32);
                    self.send_queue_event(event)?;
                    self.next();
                }
                Ok(())
            }
            false => {
                let event = QueueTabEvent::DragDownSelection(self.selection.clone());
                self.send_queue_event(event)
            }
        }
    }

    /// Moves focus to a given position in the queue.
    pub fn move_focus(&mut self, index: usize) {
        let max = self.queue.len();
        let index = if index > max { max - 1 } else { index };
        self.state.select(Some(index));
    }

    /// Jumps to current track in the queue.
    fn jump_to_current(&mut self) {
        let position = match &self.current_song {
            Some(song) => song.place.map(|place| place.pos as usize),
            None => None,
        };
        self.state.select(position)
    }

    /// Selects previous track in the queue.
    // FIXME handle offset as well to avoid the table keeping the selected track
    // at the bottom.
    fn prev(&mut self) {
        if self.state.selected().is_none() {
            self.jump_to_current();
        };
        self.state.select_previous();
    }

    /// Selects next track in the queue.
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

    /// Jumps to previous [`Album`] in the queue.
    fn prev_album(&mut self) {
        if let Some(current_position) = &self.focused() {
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

    /// Jumps to next [`Album`] in the queue.
    fn next_album(&mut self) {
        if let Some(current_position) = &self.focused() {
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

    /// Selects first track in the queue.
    pub fn first(&mut self) {
        self.state.select_first();
    }

    /// Selects last track in the queue.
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
        let mods = key_event.modifiers;
        let ctrl = mods.contains(KeyModifiers::CONTROL);
        let alt = mods.contains(KeyModifiers::ALT);

        match key_event.code {
            KeyCode::Esc => {
                self.reset_mode();
                self.clear_selection();
            }
            // actions
            KeyCode::Enter => self.play()?,
            KeyCode::Char('j') if ctrl => self.drag_down()?,
            KeyCode::Char('k') if ctrl => self.drag_up()?,
            KeyCode::Char('d') | KeyCode::Delete => self.remove()?,
            KeyCode::Char('C') => self.clear_queue()?,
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
            // selection
            KeyCode::Char('v') if alt => self.reverse_selection(),
            KeyCode::Char('v') => {
                self.enter_mode(Mode::Select);
                self.select_focused();
            }
            KeyCode::Char('V') => self.select_all(),
            KeyCode::Char('b') => self.select_album(),
            KeyCode::Char('m') => self.select_focused(),
            KeyCode::Char('J') => self.toggle_select_next(),
            KeyCode::Char('K') => self.toggle_select_prev(),
            KeyCode::Char('u') => self.deselect_focused(),
            KeyCode::Char('U') => self.clear_selection(),
            _ => {}
        }
        Ok(())
    }
}
