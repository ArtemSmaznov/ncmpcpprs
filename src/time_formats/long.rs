use std::time::Duration;

pub(crate) struct LongDuration;

impl LongDuration {
    /// Formats a given [`Duration`] into a long duration format, e.g. `4 hours, 1 minute, 44 seconds`.
    pub fn from(duration: Duration) -> String {
        let mut result = Vec::new();

        let weeks = duration.as_secs() / 60 / 60 / 24 / 7;
        let days = (duration.as_secs() / 60 / 60 / 24) % 7;
        let hours = (duration.as_secs() / 60 / 60) % 24;
        let minutes = (duration.as_secs() / 60) % 60;
        let seconds = duration.as_secs() % 60;

        if weeks > 0 {
            result.push(format!("{weeks} week{}", if weeks == 1 { "" } else { "s" }));
        }
        if days > 0 {
            result.push(format!("{days} day{}", if days == 1 { "" } else { "s" }));
        }
        if hours > 0 {
            result.push(format!("{hours} hour{}", if hours == 1 { "" } else { "s" }));
        }
        if minutes > 0 {
            result.push(format!(
                "{minutes} minute{}",
                if minutes == 1 { "" } else { "s" }
            ));
        }
        if seconds > 0 {
            result.push(format!(
                "{seconds} second{}",
                if seconds == 1 { "" } else { "s" }
            ));
        }

        result.join(", ")
    }
}

#[cfg(test)]
mod from {
    use super::*;

    #[test]
    fn one_second() {
        let duration = LongDuration::from(Duration::from_secs(1));
        assert_eq!(duration, "1 second".to_string());
    }

    #[test]
    fn just_seconds() {
        let duration = LongDuration::from(Duration::from_secs(17));
        assert_eq!(duration, "17 seconds".to_string());
    }

    #[test]
    fn one_minute_seconds() {
        let duration = LongDuration::from(Duration::from_mins(1) + Duration::from_secs(2));
        assert_eq!(duration, "1 minute, 2 seconds".to_string());
    }

    #[test]
    fn one_hour_minutes_seconds() {
        let duration = LongDuration::from(
            Duration::from_hours(1) + Duration::from_mins(7) + Duration::from_secs(2),
        );
        assert_eq!(duration, "1 hour, 7 minutes, 2 seconds".to_string());
    }

    #[test]
    fn one_day_hours_seconds() {
        let duration = LongDuration::from(
            Duration::from_hours(24) + Duration::from_hours(3) + Duration::from_secs(14),
        );
        assert_eq!(duration, "1 day, 3 hours, 14 seconds".to_string());
    }

    #[test]
    fn days_one_hour() {
        let duration = LongDuration::from(Duration::from_hours(24 * 6) + Duration::from_hours(1));
        assert_eq!(duration, "6 days, 1 hour".to_string());
    }

    #[test]
    fn one_week_seconds() {
        let duration = LongDuration::from(Duration::from_hours(24 * 7) + Duration::from_secs(56));
        assert_eq!(duration, "1 week, 56 seconds".to_string());
    }
}
