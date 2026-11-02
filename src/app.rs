use std::{
    fmt::{self, Display},
    time::Duration,
};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Playlist, Song, Status};
use ratatui::{DefaultTerminal, Frame};

use crate::{
    events::{AppEvent, Event, EventHandler},
    tabs::{
        playlists::PlaylistsTab,
        queue::{QueueTab, QueueTabEvent},
    },
};

const DEFAULT_HOST: &str = "localhost";
const DEFAULT_PORT: &str = "6600";
const DEFAULT_CROSSFADE_SEC: i64 = 5;
const SEEK_TIME: Duration = Duration::from_secs(5);
const VOLUME_STEP: i8 = 1;

/// Application.
#[derive(Debug, Default)]
pub(crate) struct App {
    mpd: Client,
    status: Status,
    current_song: Option<Song>,
    queue: Vec<Song>,
    playlists: Vec<Playlist>,
    tab: Tab,
    queue_tab: QueueTab,
    playlists_tab: PlaylistsTab,
    events: EventHandler,
    quit: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Queue,
    Playlists,
}

impl Display for Tab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (key, name) = match self {
            Tab::Queue => ("1", "Queue"),
            Tab::Playlists => ("5", "Playlists"),
        };
        write!(f, "[{key}] {name}")
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        let mut app = Self::default();
        let sender = app.events.sender();
        app.queue_tab.add_event_sender(sender);
        app
    }

    /// Establish connection to `MPD`.
    fn connect(&mut self) {
        self.mpd = match Client::connect(format!("{}:{}", DEFAULT_HOST, DEFAULT_PORT)) {
            Ok(connection) => connection,
            Err(e) => panic!("Failed to connect to MPD: {}", e),
        };
        self.pull_status();
        self.pull_current_song();
        self.pull_queue();
        self.pull_playlists();
        self.events.send(AppEvent::QueueTab);
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application
    /// with any logic that needs to be updated at a fixed frame rate e.g.
    /// polling a server, updating an animation.
    fn tick(&mut self) {
        self.pull_status();
        self.pull_current_song();
    }

    pub fn _queue(&self) -> &[Song] {
        &self.queue
    }

    pub fn _playlists(&self) -> &[Playlist] {
        &self.playlists
    }

    pub fn tab(&self) -> &Tab {
        &self.tab
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    fn pull_status(&mut self) {
        self.status = self.mpd.status().expect("Failed to pull status");
    }

    fn pull_current_song(&mut self) {
        self.current_song = self.mpd.currentsong().unwrap_or(None);
        self.queue_tab.set_current(self.current_song.as_ref());
    }

    fn pull_queue(&mut self) {
        self.queue = self.mpd.queue().unwrap_or_default();
        self.queue_tab.set_queue(self.queue.as_ref());
    }

    fn pull_playlists(&mut self) {
        self.playlists = self.mpd.playlists().unwrap_or_default();
        self.playlists_tab.set_playlists(self.playlists.as_ref());
    }

    /// Set running to false to exit the application.
    fn quit(&mut self) {
        self.quit = true;
    }

    pub fn switch_tab(&mut self, tab: Tab) {
        self.tab = tab;
    }

    pub fn play_song(&mut self, position: u32) -> Result<(), mpd::error::Error> {
        self.mpd.switch(position)
    }

    pub fn seek_backward(&mut self) -> Result<(), mpd::error::Error> {
        let (position, _) = self.status.time.unwrap_or_default();
        let position = position.saturating_sub(SEEK_TIME);
        self.mpd.rewind(position)
    }

    pub fn seek_forward(&mut self) -> Result<(), mpd::error::Error> {
        let (position, _) = self.status.time.unwrap_or_default();
        let position = position.saturating_add(SEEK_TIME);
        self.mpd.rewind(position)
    }

    pub fn remove_song_from_queue(&mut self, position: u32) -> Result<(), mpd::error::Error> {
        self.mpd.delete(position)
    }

    pub fn drag_up(&mut self, position: u32) -> Result<(), mpd::error::Error> {
        let prev_position = position.saturating_sub(1) as usize;
        self.mpd.shift(position, prev_position).or(Ok(()))
    }

    pub fn drag_down(&mut self, position: u32) -> Result<(), mpd::error::Error> {
        let next_position = position.saturating_add(1) as usize;
        self.mpd.shift(position, next_position).or(Ok(()))
    }

    /// Toggle between playing and pausing music.
    fn toggle_playback(&mut self) {
        self.mpd
            .toggle_pause()
            .expect("Failed to toggle play state");
    }

    /// Toggle `repeat` mode, flag `r`.
    fn toggle_repeat(&mut self) {
        match self.status.repeat {
            true => self.mpd.repeat(false).expect("Failed to disable repeat"),
            false => self.mpd.repeat(true).expect("Failed to enable repeat"),
        };
    }

    /// Toggle `shuffle` mode, flag `z`.
    fn toggle_shuffle(&mut self) {
        match self.status.random {
            true => self.mpd.random(false).expect("Failed to disable random"),
            false => self.mpd.random(true).expect("Failed to enable random"),
        };
    }

    /// Toggle `single` mode, flag `s`.
    fn toggle_single(&mut self) {
        match self.status.single {
            true => self.mpd.single(false).expect("Failed to disable single"),
            false => self.mpd.single(true).expect("Failed to enable single"),
        };
    }

    /// Toggle `consume` mode, flag `c`.
    fn toggle_consume(&mut self) {
        match self.status.consume {
            true => self.mpd.consume(false).expect("Failed to disable consume"),
            false => self.mpd.consume(true).expect("Failed to enable consume"),
        };
    }

    /// Toggle `cross fade`, flag `x`.
    fn toggle_crossfade(&mut self) {
        let _ = match self.status.crossfade {
            Some(_) => self.mpd.crossfade(0),
            None => self.mpd.crossfade(DEFAULT_CROSSFADE_SEC),
        };
    }

    pub fn queue_tab(&self) -> &QueueTab {
        &self.queue_tab
    }

    pub fn playlists_tab(&self) -> &PlaylistsTab {
        &self.playlists_tab
    }

    /// Increase the volume.
    pub fn volume_up(&mut self) -> color_eyre::Result<(), mpd::error::Error> {
        let volume = self.status.volume;
        self.mpd.volume(volume.saturating_add(VOLUME_STEP))
    }

    /// Decrease the volume.
    pub fn volume_down(&mut self) -> color_eyre::Result<(), mpd::error::Error> {
        let volume = self.status.volume;
        self.mpd.volume(volume.saturating_sub(VOLUME_STEP))
    }
}

impl App {
    /// Run the application's main loop.
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        self.connect();
        while !self.quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    /// Handle the events.
    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event)
                    if key_event.kind == KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                // quit
                AppEvent::Quit => self.quit(),
                // switch tabs
                AppEvent::QueueTab => self.switch_tab(Tab::Queue),
                AppEvent::PlaylistsTab => self.switch_tab(Tab::Playlists),
                // tab events
                AppEvent::Queue(event) => self.handle_queue_event(event)?,
                // playback
                AppEvent::TogglePlayback => self.toggle_playback(),
                AppEvent::ToggleRepeat => self.toggle_repeat(),
                AppEvent::ToggleShuffle => self.toggle_shuffle(),
                AppEvent::ToggleSingle => self.toggle_single(),
                AppEvent::ToggleConsume => self.toggle_consume(),
                AppEvent::ToggleCrossfade => self.toggle_crossfade(),
                AppEvent::VolumeUp => self.volume_up()?,
                AppEvent::VolumeDown => self.volume_down()?,
            },
        }
        Ok(())
    }

    /// Handle Queue tab events.
    pub fn handle_queue_event(&mut self, event: QueueTabEvent) -> color_eyre::Result<()> {
        match event {
            QueueTabEvent::PlaySong(position) => self.play_song(position)?,
            QueueTabEvent::SeekBackward => self.seek_backward()?,
            QueueTabEvent::SeekForward => self.seek_forward()?,
            QueueTabEvent::RemoveSongFromQueue(position) => {
                self.remove_song_from_queue(position)?;
                self.pull_queue();

                // ensure selection does not end up outside of queue when
                // removing last item
                match self.queue_tab.selected() {
                    Some(position) if position >= self.queue_tab.queue().len() => {
                        self.queue_tab.last();
                    }
                    _ => (),
                }
            }
            QueueTabEvent::DragUp(position) => {
                self.drag_up(position)?;
                self.pull_queue();
            }
            QueueTabEvent::DragDown(position) => {
                self.drag_down(position)?;
                self.pull_queue();
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`MusicPlayer`].
    fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            // quit
            KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            // switch tabs
            KeyCode::Char('1') => self.events.send(AppEvent::QueueTab),
            KeyCode::Char('5') => self.events.send(AppEvent::PlaylistsTab),
            // playback
            KeyCode::Char('p') => self.events.send(AppEvent::TogglePlayback),
            KeyCode::Char('r') => self.events.send(AppEvent::ToggleRepeat),
            KeyCode::Char('z') => self.events.send(AppEvent::ToggleShuffle),
            KeyCode::Char('s') => self.events.send(AppEvent::ToggleSingle),
            KeyCode::Char('c') => self.events.send(AppEvent::ToggleConsume),
            KeyCode::Char('x') => self.events.send(AppEvent::ToggleCrossfade),
            // volume
            KeyCode::Char('-') => self.events.send(AppEvent::VolumeDown),
            KeyCode::Char('=') => self.events.send(AppEvent::VolumeUp),
            _ => match self.tab {
                Tab::Queue => self.queue_tab.handle_key_event(key_event)?,
                Tab::Playlists => self.playlists_tab.handle_key_event(key_event)?,
            },
        }
        Ok(())
    }

    /// Render a single frame of the app.
    fn render(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
