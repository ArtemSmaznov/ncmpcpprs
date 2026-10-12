use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Song, Status};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Gauge, Widget},
    DefaultTerminal, Frame,
};

use crate::events::{AppEvent, Event, EventHandler};

// use crate::panes::queue::QueuePane;

const DEFAULT_HOST: &str = "localhost";
const DEFAULT_PORT: &str = "6600";
const DEFAULT_CROSSFADE_SEC: i64 = 5;

/// Application.
#[derive(Debug, Default)]
pub(crate) struct MusicPlayer {
    mpd: Client,
    current_song: Option<Song>,
    status: Status,
    events: EventHandler,
    quit: bool,
}

impl MusicPlayer {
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
        self.update();
    }

    fn update(&mut self) {
        self.current_song = self.mpd.currentsong().expect("Failed to get current track");
        self.status = self.mpd.status().expect("Failed to get status");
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

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application
    /// with any logic that needs to be updated at a fixed frame rate e.g.
    /// polling a server, updating an animation.
    fn tick(&mut self) {
        self.update();
    }

    /// Set running to false to exit the application.
    fn quit(&mut self) {
        self.quit = true;
    }
}

impl MusicPlayer {
    /// Run the application's main loop.
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        self.connect();
        while !self.quit {
            terminal.draw(|frame| self.draw(frame))?;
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
            KeyCode::Char('p') => self.events.send(AppEvent::TogglePlayback),
            KeyCode::Char('r') => self.events.send(AppEvent::ToggleRepeat),
            KeyCode::Char('z') => self.events.send(AppEvent::ToggleShuffle),
            KeyCode::Char('s') => self.events.send(AppEvent::ToggleSingle),
            KeyCode::Char('c') => self.events.send(AppEvent::ToggleConsume),
            KeyCode::Char('x') => self.events.send(AppEvent::ToggleCrossfade),
            KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            _ => {}
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Widget for &MusicPlayer {
    /// Renders the user interface widgets.
    fn render(self, area: Rect, buf: &mut Buffer) {
        // let pane = QueuePane::default();
        // pane.render(area, buf);

        let pane_layout = Layout::vertical([
            Constraint::Max(1),
            Constraint::Fill(1),
            Constraint::Max(1),
            Constraint::Max(1),
        ]);
        let [title_area, artist_area, _, progress_bar_area] = pane_layout.areas(area);

        let (title, artist) = match self.current_song.clone() {
            Some(current) => (
                current.title.unwrap_or("unknown".to_string()),
                current.artist.unwrap_or("unknown".to_string()),
            ),
            None => ("-".to_string(), "-".to_string()),
        };

        let (elapsed, duration) = self.status.time.unwrap_or_default();
        let elapsed_display = display_duration(elapsed);
        let duration_display = display_duration(duration);

        let state = match self.status.state {
            mpd::State::Stop => "stopped",
            mpd::State::Play => "playing",
            mpd::State::Pause => "paused",
        };

        let volume = self.status.volume;

        let flags: String = format!(
            "{}{}{}{}{}{}",
            if self.status.repeat { 'r' } else { '-' },
            if self.status.random { 'z' } else { '-' },
            if self.status.single { 's' } else { '-' },
            if self.status.consume { 'c' } else { '-' },
            match self.status.crossfade {
                Some(_) => 'x',
                None => '-',
            },
            match self.status.updating_db {
                Some(_) => 'U',
                None => '-',
            },
        );

        Block::new()
            .title_top(
                Line::from(format!("{}/{}", &elapsed_display, &duration_display).bold())
                    .left_aligned(),
            )
            .title_top(Line::from(title.bold()).centered())
            .title_top(Line::from(format!("Vol: {}%", volume)).right_aligned())
            .borders(Borders::TOP)
            .render(title_area, buf);

        Block::new()
            .title_top(Line::from(format!("[{}]", &state).bold()).left_aligned())
            .title_top(Line::from(artist).fg(Color::Yellow).bold().centered())
            .title_top(Line::from(format!("[{}]", flags).bold()).right_aligned())
            .render(artist_area, buf);

        Gauge::default()
            .gauge_style(Style::default().fg(Color::Green))
            .ratio(elapsed.as_secs_f64() / duration.as_secs_f64())
            .render(progress_bar_area, buf);
    }
}

fn display_duration(duration: Duration) -> String {
    let days = duration.as_secs() / 60 / 60 / 24;
    let hours = (duration.as_secs() / 60 / 60) % 24;
    let minutes = (duration.as_secs() / 60) % 60;
    let seconds = duration.as_secs() % 60;

    if days > 0 {
        format!("{days}d {hours}:{minutes:02}:{seconds:02}")
    } else if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod duration {
    use super::*;

    #[test]
    fn just_seconds() {
        let duration = Duration::from_secs(1);
        assert_eq!(display_duration(duration), "0:01".to_string());
    }

    #[test]
    fn one_minute_seconds() {
        let duration = Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(display_duration(duration), "1:01".to_string());
    }

    #[test]
    fn one_hour_minutes_seconds() {
        let duration = Duration::from_hours(1) + Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(display_duration(duration), "1:01:01".to_string());
    }

    #[test]
    fn one_day_hours_minutes_seconds() {
        let duration = Duration::from_hours(24)
            + Duration::from_hours(1)
            + Duration::from_mins(1)
            + Duration::from_secs(1);
        assert_eq!(display_duration(duration), "1d 1:01:01".to_string());
    }

    #[test]
    fn no_minutes() {
        let duration = Duration::from_hours(1) + Duration::from_secs(1);
        assert_eq!(display_duration(duration), "1:00:01".to_string());
    }

    #[test]
    fn just_days() {
        let duration = Duration::from_hours(5 * 24);
        assert_eq!(display_duration(duration), "5d 0:00:00".to_string());
    }
}
