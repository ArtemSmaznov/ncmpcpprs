use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Gauge, Widget},
};

use crate::{
    player::MusicPlayer,
    widgets::{footer::PlayerFooter, header::PlayerHeader},
};

impl Widget for &MusicPlayer {
    /// Renders the user interface widgets.
    fn render(self, area: Rect, buf: &mut Buffer) {
        let pane_layout =
            Layout::vertical([Constraint::Max(2), Constraint::Fill(1), Constraint::Max(2)]);

        let [header_area, _, footer_area] = pane_layout.areas(area);
        let (elapsed, duration) = self.status.time.unwrap_or_default();
        let status = self.status.clone();
        let current_song = self.current_song.clone();

        PlayerHeader::new(status, current_song).render(header_area, buf);
        PlayerFooter::new(elapsed, duration).render(footer_area, buf);
    }
}

impl Widget for &PlayerHeader {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let layout = Layout::vertical([Constraint::Max(1), Constraint::Max(1)]);

        let [first_line, second_line] = layout.areas(area);

        // FIXME
        let (title, artist, album) = match self.current_song.clone() {
            Some(current) => (
                current.title.unwrap_or("unknown".to_string()),
                current.artist.unwrap_or("unknown".to_string()),
                current
                    .tags
                    .iter()
                    .find(|tag| tag.0 == "Album")
                    .expect("no Album tag on Song")
                    .1
                    .clone(),
            ),
            None => ("-".to_string(), "-".to_string(), "-".to_string()),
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
            .title_top(
                Line::from_iter([
                    artist.yellow().bold(),
                    " - ".fg(Color::default()),
                    album.cyan(),
                ])
                .centered(),
            )
            .title_top(Line::from(format!("[{}]", self.flags()).bold()).right_aligned())
            .render(second_line, buf);
    }
}

impl Widget for &PlayerFooter {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        // FIXME convert into a new type
        if self.duration.is_zero() {
            return;
        }

        let progress = self.elapsed.as_secs_f64() / self.duration.as_secs_f64();
        let progress = if (0.0..=1.0).contains(&progress) {
            progress
        } else {
            0.0
        };

        Gauge::default()
            .block(
                Block::new()
                    .title_top(
                        Line::from(self.timestamp(self.elapsed))
                            .bold()
                            .left_aligned(),
                    )
                    .title_top(
                        Line::from(self.timestamp(self.duration))
                            .bold()
                            .right_aligned(),
                    ),
            )
            .gauge_style(Style::default().green().bold())
            .ratio(progress)
            .render(area, buf);
    }
}
