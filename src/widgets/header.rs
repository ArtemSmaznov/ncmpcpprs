use mpd::{Song, Status};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, Borders, Widget},
};

/// Player header with song and playback info.
#[derive(Debug, Default)]
pub(crate) struct PlayerHeader {
    status: Status,
    current_song: Option<Song>,
}

impl PlayerHeader {
    /// Constructs a new instance of [`PlayerHeader`].
    pub fn new(status: Status, current_song: Option<Song>) -> Self {
        Self {
            status,
            current_song,
        }
    }

    /// Returns playback flags to display in the UI, e.g. `[rzscxU]`
    pub fn flags(&self) -> String {
        let off = '-';
        format!(
            "{}{}{}{}{}{}",
            if self.status.repeat { 'r' } else { off },
            if self.status.random { 'z' } else { off },
            if self.status.single { 's' } else { off },
            if self.status.consume { 'c' } else { off },
            if self.status.crossfade.is_some() {
                'x'
            } else {
                off
            },
            if self.status.updating_db.is_some() {
                'U'
            } else {
                off
            },
        )
    }
}

impl Widget for PlayerHeader {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let layout = Layout::vertical([Constraint::Max(1), Constraint::Max(1)]);

        let [first_line, second_line] = layout.areas(area);

        let (title, artist) = match self.current_song.clone() {
            Some(current) => (
                current.title.unwrap_or("unknown".to_string()),
                current.artist.unwrap_or("unknown".to_string()),
            ),
            None => ("-".to_string(), "-".to_string()),
        };

        let state = match self.status.state {
            mpd::State::Stop => "stopped",
            mpd::State::Play => "playing",
            mpd::State::Pause => "paused",
        };

        let volume = self.status.volume;

        Block::new()
            .title_top(Line::from(title.bold()).centered())
            .title_top(Line::from(format!("Vol: {}%", volume)).right_aligned())
            .borders(Borders::TOP)
            .render(first_line, buf);

        Block::new()
            .title_top(Line::from(format!("[{}]", &state).bold()).left_aligned())
            .title_top(Line::from(artist).fg(Color::Yellow).bold().centered())
            .title_top(Line::from(format!("[{}]", self.flags()).bold()).right_aligned())
            .render(second_line, buf);
    }
}
