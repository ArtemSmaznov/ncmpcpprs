use std::time::Duration;

use ratatui::{
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Gauge, Widget},
};

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    elapsed: Duration,
    duration: Duration,
}

impl PlayerFooter {
    /// Constructs a new instance of [`PlayerFooter`].
    pub fn new(elapsed: Duration, duration: Duration) -> Self {
        Self { elapsed, duration }
    }
}

impl PlayerFooter {
    /// Formats a given [`Duration`] into a timestamp format, e.g. `1:19:48`.
    pub fn timestamp(duration: Duration) -> String {
        let days = duration.as_secs() / 60 / 60 / 24;
        let hours = (duration.as_secs() / 60 / 60) % 24;
        let minutes = (duration.as_secs() / 60) % 60;
        let seconds = duration.as_secs() % 60;

        if days > 0 {
            return format!("{days}d {hours}:{minutes:02}:{seconds:02}");
        }
        if hours > 0 {
            return format!("{hours}:{minutes:02}:{seconds:02}");
        }
        format!("{minutes}:{seconds:02}")
    }
}

impl Widget for PlayerFooter {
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
                        Line::from(Self::timestamp(self.elapsed))
                            .bold()
                            .left_aligned(),
                    )
                    .title_top(
                        Line::from(Self::timestamp(self.duration))
                            .bold()
                            .right_aligned(),
                    ),
            )
            .gauge_style(Style::default().green().bold())
            .ratio(progress)
            .render(area, buf);
    }
}

#[cfg(test)]
mod timestamp {
    use super::*;

    #[test]
    fn just_seconds() {
        let duration = Duration::from_secs(1);
        assert_eq!(PlayerFooter::timestamp(duration), "0:01".to_string());
    }

    #[test]
    fn one_minute_seconds() {
        let duration = Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(PlayerFooter::timestamp(duration), "1:01".to_string());
    }

    #[test]
    fn one_hour_minutes_seconds() {
        let duration = Duration::from_hours(1) + Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(PlayerFooter::timestamp(duration), "1:01:01".to_string());
    }

    #[test]
    fn one_day_hours_minutes_seconds() {
        let duration = Duration::from_hours(24)
            + Duration::from_hours(1)
            + Duration::from_mins(1)
            + Duration::from_secs(1);
        assert_eq!(PlayerFooter::timestamp(duration), "1d 1:01:01".to_string());
    }

    #[test]
    fn no_minutes() {
        let duration = Duration::from_hours(1) + Duration::from_secs(1);
        assert_eq!(PlayerFooter::timestamp(duration), "1:00:01".to_string());
    }

    #[test]
    fn just_days() {
        let duration = Duration::from_hours(5 * 24);
        assert_eq!(PlayerFooter::timestamp(duration), "5d 0:00:00".to_string());
    }
}
