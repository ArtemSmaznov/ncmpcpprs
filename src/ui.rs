use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span, Text, ToSpan},
    widgets::{Block, Borders, Cell, Gauge, List, Paragraph, Row, StatefulWidget, Table, Widget},
};

use crate::{
    app::{App, Tab},
    tabs::{playlists::PlaylistsTab, queue::QueueTab},
    time_formats::{long::LongDuration, timestamp::Timestamp},
    widgets::{
        flags::Flags, footer::PlayerFooter, header::PlayerHeader, modeline::Modeline,
        song_info::SongInfo,
    },
};

// application as a whole

impl Widget for &App {
    /// Renders the user interface widgets.
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout =
            Layout::vertical([Constraint::Max(2), Constraint::Fill(1), Constraint::Max(2)]);

        let [header_area, body_area, footer_area] = layout.areas(area);
        let playback_state = self.status().state;
        let current_song = self.current_song();
        let (elapsed, duration) = self.status().time.unwrap_or_default();
        let volume = self.status().volume;
        let flags = Flags::new(
            self.status().repeat,
            self.status().random,
            self.status().single,
            self.status().consume,
            self.status().crossfade.is_some(),
            self.status().updating_db.is_some(),
        );
        let error = self.status().error.as_deref();

        PlayerHeader::new(self.tab(), &playback_state, current_song, volume, flags)
            .render(header_area, buf);

        match self.tab() {
            Tab::Queue => self.queue_tab().render(body_area, buf),
            Tab::Playlists => self.playlists_tab().render(body_area, buf),
        }

        PlayerFooter::new(&playback_state, &elapsed, &duration, error).render(footer_area, buf);
    }
}

// global player elements

impl<'a> Widget for &PlayerHeader<'a> {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let mut header = Block::new();

        let tab = self.tab();
        let volume = self.volume();
        let flags = self.flags();
        let state = match self.state() {
            mpd::State::Stop => "stopped",
            mpd::State::Play => "playing",
            mpd::State::Pause => "paused",
        };
        let color = match self.state() {
            mpd::State::Play => Style::new().green(),
            mpd::State::Pause => Style::new().yellow(),
            mpd::State::Stop => Style::new().blue(),
        };

        header = header.title_top(Line::from(tab.to_span()).left_aligned());
        header = header.title_bottom(
            Line::from_iter([
                Span::from("["),
                Span::from(state).style(color),
                Span::from("]"),
            ])
            .bold()
            .left_aligned(),
        );

        if let Some(song) = self.current_song() {
            let mut album_suffixed = Vec::with_capacity(1);
            let title = song.title.to_owned().unwrap_or(String::from("unknown"));
            let artist = song.artist.to_owned().unwrap_or(String::from("unknown"));

            header = header.title_top(
                Line::from_iter([
                    Span::from("──┤ ").black(),
                    Span::from(title).bold(),
                    Span::from(" ├──").black(),
                ])
                .centered(),
            );
            album_suffixed.push(Span::from(artist).bold().yellow());

            if let Some((_, album)) = song.tags.iter().find(|(key, _)| key == "Album") {
                album_suffixed.push(Span::from(" · "));
                album_suffixed.push(Span::from(album.clone()).cyan());

                if let Some((_, year)) = song.tags.iter().find(|(key, _)| key == "Date") {
                    album_suffixed.push(Span::from(" ("));
                    album_suffixed.push(Span::from(year.clone()).yellow());
                    album_suffixed.push(Span::from(")"));
                }

                header = header.title_bottom(Line::from(album_suffixed).centered());
            }
        }

        header = header.title_top(Line::from(format!("Vol: {volume}%")).right_aligned());
        header = header.title_bottom(Line::from(format!("{flags}")).bold().right_aligned());

        header.render(area, buf);
    }
}

impl<'a> Widget for &Modeline<'a> {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        Paragraph::new(self.line().to_owned())
            .block(
                Block::new()
                    .borders(Borders::TOP | Borders::BOTTOM)
                    .border_style(Style::new().black()),
            )
            .centered()
            .render(area, buf);
    }
}

impl Widget for &PlayerFooter {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        // FIXME convert into a new type
        if self.duration().is_zero() {
            return;
        }

        let progress = self.elapsed().as_secs_f64() / self.duration().as_secs_f64();
        let progress = if (0.0..=1.0).contains(&progress) {
            progress
        } else {
            0.0
        };

        let color = match self.state() {
            mpd::State::Play => Style::new().green(),
            mpd::State::Pause => Style::new().light_yellow(),
            _ => Style::new().red(),
        };

        let mut progress_bar = Gauge::default()
            .block(
                Block::new()
                    .title_top(
                        Line::from(Timestamp::from(self.elapsed()))
                            .bold()
                            .left_aligned(),
                    )
                    .title_top(
                        Line::from(Timestamp::from(self.duration()))
                            .bold()
                            .right_aligned(),
                    ),
            )
            .gauge_style(color.bold())
            .use_unicode(true)
            .ratio(progress);

        if let Some(error) = self.error() {
            progress_bar = progress_bar
                .label(error)
                .gauge_style(Style::new().red())
                .ratio(0.0);
        }

        progress_bar.render(area, buf);
    }
}

// tabs

impl Widget for &QueueTab {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let layout = Layout::vertical([Constraint::Max(3), Constraint::Fill(1)]);
        let [modeline_area, body_area] = layout.areas(area);

        // modeline

        let selected_tracks = self.selection().len();
        let tracks = self.queue().len();
        let length = LongDuration::from(
            self.queue()
                .iter()
                .filter_map(|song| song.duration)
                .sum::<Duration>(),
        );

        let mut line = Line::from("");
        if !self.selection().is_empty() {
            line.push_span("[".magenta());
            line.push_span(selected_tracks.to_span().magenta());
            line.push_span("/".magenta());
            line.push_span(tracks.to_span().magenta().bold());
            line.push_span("]".magenta());
        } else {
            line.push_span(tracks.to_span().bold());
        };
        line.push_span(" tracks");
        if tracks > 0 {
            line.push_span(" | ");
            line.push_span("length: ".bold());
            line.push_span(&length);
        }

        Modeline::from(line).render(modeline_area, buf);

        // main body

        let header = Row::new(["Artist", "Track", "Title", "Album", "Time"]).bottom_margin(1);
        let mut rows = Vec::new();
        let widths = [
            Constraint::Fill(1),
            Constraint::Max(5),
            Constraint::Fill(3),
            Constraint::Fill(1),
            Constraint::Max(7),
        ];

        self.queue().to_owned().into_iter().for_each(|song| {
            let currently_playing = Some(&song) == self.current_song();
            let index = song.place.unwrap().pos as usize;
            let song_is_selected = self.is_selected(index);

            let mut artist = Cell::new(song.artist.unwrap_or_default()).yellow();
            let mut track = Cell::from(
                Line::from(match song.tags.iter().find(|(key, _)| key == "Track") {
                    Some((_, track)) => track.to_owned(),
                    None => String::from(""),
                })
                .right_aligned(),
            )
            .green();

            let mut title = Cell::new(
                song.title.unwrap_or(
                    song.file
                        .split('/')
                        .next_back()
                        .unwrap_or(&song.file)
                        .to_string(),
                ),
            );
            let mut album = Cell::new(
                song.tags
                    .iter()
                    .find(|(key, _)| key == "Album")
                    .unwrap_or(&(String::default(), String::default()))
                    .1
                    .to_owned(),
            )
            .cyan();

            let duration = Cell::from(
                Line::from(Timestamp::from(song.duration.unwrap_or_default())).right_aligned(),
            )
            .magenta();

            if song_is_selected {
                artist = artist.magenta();
                track = track.magenta();
                title = title.magenta();
                album = album.magenta();
            }
            let mut row = Row::new([artist, track, title, album, duration]);
            if currently_playing {
                row = row.bold();
                row = row.on_black();
            }
            if song_is_selected {
                row = row.magenta();
            }
            rows.push(row);
        });

        StatefulWidget::render(
            Table::new(rows, widths)
                .header(header.bold().yellow())
                .column_spacing(2)
                .row_highlight_style(Style::new().reversed()),
            body_area,
            buf,
            &mut self.table_state(),
        );
    }
}

impl Widget for &PlaylistsTab {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let layout = Layout::vertical([Constraint::Max(3), Constraint::Fill(1)]);
        let [modeline_area, body_area] = layout.areas(area);

        // modeline

        let count = self.playlists().len();
        let tracks = self.songs().len();

        let mut line = Line::from(count.to_span().bold());
        line.push_span(" playlists");
        if tracks > 0 {
            line.push_span(" | ");
            line.push_span("tracks: ".bold());
            line.push_span(tracks.to_span());
        }

        Modeline::from(line).render(modeline_area, buf);

        // main body

        let layout = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(2)]);
        let [playlists_area, tracks_area] = layout.areas(body_area);

        // playlists

        let layout = Layout::vertical([Constraint::Max(2), Constraint::Fill(1)]);
        let [header_area, playlists_area] = layout.areas(playlists_area);

        Widget::render(Line::from("Playlists").bold().yellow(), header_area, buf);
        StatefulWidget::render(
            List::new(
                self.playlists()
                    .to_owned()
                    .into_iter()
                    .map(|playlist| Text::from(playlist.name).yellow())
                    .collect::<Vec<_>>(),
            )
            .highlight_style(Style::new().reversed()),
            playlists_area,
            buf,
            &mut self.state(),
        );

        // tracks

        let layout = Layout::vertical([Constraint::Max(2), Constraint::Fill(1)]);
        let [header_area, tracks_area] = layout.areas(tracks_area);

        Widget::render(Line::from("Tracks").bold().yellow(), header_area, buf);
        StatefulWidget::render(
            List::new(
                self.songs()
                    .to_owned()
                    .into_iter()
                    .map(|song| Text::from(song).yellow())
                    .collect::<Vec<_>>(),
            )
            .highlight_style(Style::new().reversed()),
            tracks_area,
            buf,
            &mut self.tracks_state(),
        );
    }
}

// other windows

impl Widget for &SongInfo {
    /// Renders the widget.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let mut rows = Vec::new();

        self.song().tags.iter().for_each(|(key, value)| {
            let key = Cell::from(key.to_owned());
            let value = Cell::from(value.to_owned());

            rows.push(Row::new([key.bold().magenta(), value.yellow()]));
        });

        Widget::render(
            Table::new(rows, [Constraint::Max(30), Constraint::Fill(1)])
                .header(Row::new(["Tags"]).bottom_margin(1).bold().yellow())
                .column_spacing(2)
                .row_highlight_style(Style::new().bold().on_gray().reversed()),
            area,
            buf,
        );
    }
}
