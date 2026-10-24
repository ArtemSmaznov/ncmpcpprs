use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Playlist, Song, Status};
use ratatui::{DefaultTerminal, Frame};

use crate::{
    events::{AppEvent, Event, EventHandler},
    tabs::{playlists::PlaylistsTab, queue::QueueTab},
};

const DEFAULT_HOST: &str = "localhost";
const DEFAULT_PORT: &str = "6600";
const DEFAULT_CROSSFADE_SEC: i64 = 5;

/// Application.
#[derive(Debug, Default)]
pub(crate) struct App {
    tab: Tab,
    mpd: Client,
    status: Status,
    current_song: Option<Song>,
    queue: Vec<Song>,
    playlists: Vec<Playlist>,
    events: EventHandler,
    quit: bool,
}

#[derive(Debug)]
pub(crate) enum Tab {
    Queue(QueueTab),
    Playlists(PlaylistsTab),
}

impl Default for Tab {
    fn default() -> Self {
        Self::Queue(Default::default())
    }
}

impl App {
    /// Constructs a new instance of [`MusicPlayer`].
    pub fn new() -> Self {
        Self::default()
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

    pub fn _tab_mut(&mut self) -> &Tab {
        &mut self.tab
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
    }

    fn pull_queue(&mut self) {
        self.queue = self.mpd.queue().unwrap_or_default();
    }

    fn pull_playlists(&mut self) {
        self.playlists = self.mpd.playlists().unwrap_or_default()
    }

    pub fn switch_tab(&mut self, tab: Tab) {
        self.tab = tab;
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

    /// Set running to false to exit the application.
    fn quit(&mut self) {
        self.quit = true;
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
                AppEvent::QueueTab => {
                    self.switch_tab(Tab::Queue(QueueTab::new(self.current_song(), &self.queue)))
                }
                AppEvent::PlaylistsTab => {
                    self.switch_tab(Tab::Playlists(PlaylistsTab::new(&self.playlists)))
                }
                AppEvent::TogglePlayback => self.toggle_playback(),
                AppEvent::ToggleRepeat => self.toggle_repeat(),
                AppEvent::ToggleShuffle => self.toggle_shuffle(),
                AppEvent::ToggleSingle => self.toggle_single(),
                AppEvent::ToggleConsume => self.toggle_consume(),
                AppEvent::ToggleCrossfade => self.toggle_crossfade(),
                AppEvent::Quit => self.quit(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`MusicPlayer`].
    fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            // tabs
            KeyCode::Char('1') => self.events.send(AppEvent::QueueTab),
            KeyCode::Char('5') => self.events.send(AppEvent::PlaylistsTab),
            // playback
            KeyCode::Char('p') => self.events.send(AppEvent::TogglePlayback),
            KeyCode::Char('r') => self.events.send(AppEvent::ToggleRepeat),
            KeyCode::Char('z') => self.events.send(AppEvent::ToggleShuffle),
            KeyCode::Char('s') => self.events.send(AppEvent::ToggleSingle),
            KeyCode::Char('c') => self.events.send(AppEvent::ToggleConsume),
            KeyCode::Char('x') => self.events.send(AppEvent::ToggleCrossfade),
            // quit
            KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            _ => {}
        }
        Ok(())
    }

    /// Render a single frame of the app.
    fn render(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
