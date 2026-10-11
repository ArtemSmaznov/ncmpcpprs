use std::{io, sync::mpsc, thread, time::Duration};

use crossterm::event::{self, KeyCode, KeyEvent, KeyEventKind};
use mpd::{Client, Song, Status};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Gauge, Widget},
    DefaultTerminal, Frame,
};

use crate::events::Event;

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
    background_progress: f64,
}

impl MusicPlayer {
    fn connect(&mut self) {
        self.mpd = match Client::connect(format!("{}:{}", DEFAULT_HOST, DEFAULT_PORT)) {
            Ok(connection) => connection,
            Err(e) => panic!("Failed to connect to MPD: {}", e),
        };
    }

    fn update(&mut self) {
        self.current_song = self.mpd.currentsong().expect("Failed to get current track");
        self.status = self.mpd.status().expect("Failed to get status");
    }

    fn toggle_pause(&mut self) {
        self.mpd
            .toggle_pause()
            .expect("Failed to toggle play state");
    }

    fn toggle_repeat(&mut self) {
        match self.status.repeat {
            true => self.mpd.repeat(false).expect("Failed to disable repeat"),
            false => self.mpd.repeat(true).expect("Failed to enable repeat"),
        };
    }

    fn toggle_shuffle(&mut self) {
        match self.status.random {
            true => self.mpd.random(false).expect("Failed to disable random"),
            false => self.mpd.random(true).expect("Failed to enable random"),
        };
    }

    fn toggle_single(&mut self) {
        match self.status.single {
            true => self.mpd.single(false).expect("Failed to disable single"),
            false => self.mpd.single(true).expect("Failed to enable single"),
        };
    }

    fn toggle_consume(&mut self) {
        match self.status.consume {
            true => self.mpd.consume(false).expect("Failed to disable consume"),
            false => self.mpd.consume(true).expect("Failed to enable consume"),
        };
    }

    fn toggle_crossfade(&mut self) {
        let _ = match self.status.crossfade {
            Some(_) => self.mpd.crossfade(0),
            None => self.mpd.crossfade(5),
        };
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl MusicPlayer {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.connect();

        let (event_tx, event_rx) = mpsc::channel::<Event>();

        let tx = event_tx.clone();
        thread::spawn(move || {
            Self::handle_input_events(tx);
        });

        let tx = event_tx.clone();
        thread::spawn(move || {
            run_background_tread(tx);
        });

        while !self.exit {
            self.update();
            match event_rx.recv().unwrap() {
                Event::Input(key_event) => self.handle_key_event(key_event),
                Event::Progress(progress) => self.background_progress = progress,
            };
            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.kind != KeyEventKind::Press {
            return;
        }

        match key_event.code {
            KeyCode::Char('p') => self.toggle_pause(),
            KeyCode::Char('r') => self.toggle_repeat(),
            KeyCode::Char('z') => self.toggle_shuffle(),
            KeyCode::Char('s') => self.toggle_single(),
            KeyCode::Char('c') => self.toggle_consume(),
            KeyCode::Char('x') => self.toggle_crossfade(),
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl MusicPlayer {
    fn handle_input_events(tx: mpsc::Sender<Event>) {
        loop {
            match event::read().unwrap() {
                // it's important to check that the event is a key press event as
                // crossterm also emits key release and repeat events on Windows.
                event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    tx.send(Event::Input(key_event)).unwrap()
                }
                _ => {}
            }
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
            .gauge_style(Style::default().fg(Color::Green))
            // .ratio(elapsed.as_secs_f64() / duration.as_secs_f64())
            .ratio(self.background_progress)
            .render(progress_bar_area, buf);
    }
}

fn run_background_tread(tx: mpsc::Sender<Event>) {
    let mut progress = 0_f64;
    let increment = 0.01_f64;
    loop {
        thread::sleep(Duration::from_millis(100));
        progress += increment;
        progress = progress.min(1_f64);
        tx.send(Event::Progress(progress)).unwrap();
    }
}
