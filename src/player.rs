use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Song, Status};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, Borders, Gauge, Widget},
    DefaultTerminal, Frame,
};

// use crate::panes::queue::QueuePane;

const DEFAULT_HOST: &str = "localhost";
const DEFAULT_PORT: &str = "6600";

#[derive(Debug, Default)]
pub(crate) struct MusicPlayer {
    mpd: Client,
    current_song: Option<Song>,
    status: Status,
    // current_queue: Option<_>,
    // playlists: Vec<_>,
    exit: bool,
}

impl MusicPlayer {
    fn connect(&mut self) {
        self.mpd = match Client::connect(format!("{}:{}", DEFAULT_HOST, DEFAULT_PORT)) {
            Ok(connection) => connection,
            Err(e) => panic!("Failed to connect to MPD: {}", e),
        };
    }

    fn featch_current_song(&mut self) {
        self.current_song = self.mpd.currentsong().expect("Failed to get current track");
        self.status = self.mpd.status().expect("Failed to get status");
    }

    fn toggle_pause(&mut self) {
        self.mpd
            .toggle_pause()
            .expect("Failed to toggle play state");
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl MusicPlayer {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.connect();

        while !self.exit {
            self.featch_current_song();

            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('p') => self.toggle_pause(),
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }
}

impl Widget for &MusicPlayer {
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
            .title_top(Line::from(format!("{:?}/{:?}", &elapsed, &duration)).left_aligned())
            .title_top(Line::from(title.bold()).centered())
            .title_top(Line::from(format!("Vol: {}%", volume)).right_aligned())
            .borders(Borders::TOP)
            .render(title_area, buf);
        Block::new()
            .title_top(Line::from(format!("[{}]", &state)).left_aligned())
            .title_top(Line::from(artist).fg(Color::Yellow).bold().centered())
            .title_top(Line::from(format!("[{}]", flags).bold()).right_aligned())
            .render(artist_area, buf);

        Gauge::default()
            .ratio(elapsed.as_secs_f64() / duration.as_secs_f64())
            .render(progress_bar_area, buf);
    }
}
