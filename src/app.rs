use std::fmt::{self, Display};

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

    fn prev(&mut self) {
        match self.tab {
            Tab::Queue => self.queue_tab.prev(),
            Tab::Playlists => self.playlists_tab.prev(),
        }
    }

    fn next(&mut self) {
        match self.tab {
            Tab::Queue => self.queue_tab.next(),
            Tab::Playlists => self.playlists_tab.next(),
        }
    }

    fn first(&mut self) {
        match self.tab {
            Tab::Queue => self.queue_tab.first(),
            Tab::Playlists => {}
        }
    }

    fn last(&mut self) {
        match self.tab {
            Tab::Queue => self.queue_tab.last(),
            Tab::Playlists => {}
        }
    }

    fn jump_to_current(&mut self) {
        match self.tab {
            Tab::Queue => self.queue_tab.jump_to_current(),
            Tab::Playlists => {}
        }
    }

    fn action(&mut self) -> Result<(), mpd::error::Error> {
        match self.tab {
            Tab::Queue => match self.queue_tab.selected() {
                Some(position) => self.mpd.switch(position as u32),
                None => Ok(()),
            },
            Tab::Playlists => Ok(()),
        }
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

    pub fn queue_tab(&self) -> &QueueTab {
        &self.queue_tab
    }

    // pub fn queue_tab_mut(&mut self) -> &mut QueueTab {
    //     &mut self.queue_tab
    // }

    pub fn playlists_tab(&self) -> &PlaylistsTab {
        &self.playlists_tab
    }

    // pub fn playlists_tab_mut(&mut self) -> &mut PlaylistsTab {
    //     &mut self.playlists_tab
    // }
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
                AppEvent::QueueTab => self.switch_tab(Tab::Queue),
                AppEvent::PlaylistsTab => self.switch_tab(Tab::Playlists),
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
            // quit
            KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Enter => {
                let _ = self.action();
            }
            // navigation
            KeyCode::Char('o') | KeyCode::Char('.') => self.jump_to_current(),
            KeyCode::Char('j') | KeyCode::Down => self.next(),
            KeyCode::Char('k') | KeyCode::Up => self.prev(),
            KeyCode::Char('g') | KeyCode::Home => self.first(),
            KeyCode::Char('G') | KeyCode::End => self.last(),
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
            _ => {}
        }
        Ok(())
    }

    /// Render a single frame of the app.
    fn render(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
