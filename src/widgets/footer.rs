use std::time::Duration;

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    pub(crate) elapsed: Duration,
    pub(crate) duration: Duration,
}

impl PlayerFooter {
    /// Constructs a new instance of [`PlayerFooter`].
    pub fn new(elapsed: Duration, duration: Duration) -> Self {
        Self { elapsed, duration }
    }

    /// Formats a given [`Duration`] into a timestamp format, e.g. `1:19:48`.
    pub fn timestamp(&self, duration: Duration) -> String {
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

#[cfg(test)]
mod timestamp {
    use super::*;

    #[test]
    fn just_seconds() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_secs(1);
        assert_eq!(footer.timestamp(duration), "0:01".to_string());
    }

    #[test]
    fn one_minute_seconds() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(footer.timestamp(duration), "1:01".to_string());
    }

    #[test]
    fn one_hour_minutes_seconds() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_hours(1) + Duration::from_mins(1) + Duration::from_secs(1);
        assert_eq!(footer.timestamp(duration), "1:01:01".to_string());
    }

    #[test]
    fn one_day_hours_minutes_seconds() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_hours(24)
            + Duration::from_hours(1)
            + Duration::from_mins(1)
            + Duration::from_secs(1);
        assert_eq!(footer.timestamp(duration), "1d 1:01:01".to_string());
    }

    #[test]
    fn no_minutes() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_hours(1) + Duration::from_secs(1);
        assert_eq!(footer.timestamp(duration), "1:00:01".to_string());
    }

    #[test]
    fn just_days() {
        let footer = PlayerFooter::default();
        let duration = Duration::from_hours(5 * 24);
        assert_eq!(footer.timestamp(duration), "5d 0:00:00".to_string());
    }
}
