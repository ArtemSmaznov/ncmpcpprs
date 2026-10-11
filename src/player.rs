use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Song};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::Line,
    widgets::Widget,
    DefaultTerminal, Frame,
};

// use crate::panes::queue::QueuePane;

const DEFAULT_HOST: &str = "localhost";
const DEFAULT_PORT: &str = "6600";

#[derive(Debug, Default)]
pub(crate) struct MusicPlayer {
    mpd: Client,
    current_song: Option<Song>,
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

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![Constraint::Max(1), Constraint::Max(1)])
            .split(area);

        let (title, artist) = match self.current_song.clone() {
            Some(current) => (
                current.title.unwrap_or("unknown".to_string()),
                current.artist.unwrap_or("unknown".to_string()),
            ),
            None => ("-".to_string(), "-".to_string()),
        };

        Line::from(title)
            .alignment(Alignment::Center)
            .render(layout[0], buf);

        Line::from(artist)
            .alignment(Alignment::Center)
            .render(layout[1], buf);
    }
}
