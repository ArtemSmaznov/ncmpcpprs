use std::time::Duration;

pub(crate) struct Timestamp;

impl Timestamp {
    /// Formats a given [`Duration`] into a timestamp format, e.g. `1:19:48`.
    pub fn from(duration: Duration) -> String {
        let mut result = Vec::new();

        let hours = duration.as_secs() / 60 / 60;
        let minutes = (duration.as_secs() / 60) % 60;
        let seconds = duration.as_secs() % 60;

        if hours > 0 {
            result.push(format!("{hours}"));
            result.push(format!("{minutes:02}"));
        } else {
            result.push(format!("{minutes}"));
        }
        result.push(format!("{seconds:02}"));

        result.join(":")
    }
}

#[cfg(test)]
mod from {
    use super::*;

    #[test]
    fn just_seconds() {
        let duration = Timestamp::from(Duration::from_secs(1));
        assert_eq!(duration, "0:01".to_string());
    }

    #[test]
    fn one_minute_seconds() {
        let duration = Timestamp::from(Duration::from_mins(1) + Duration::from_secs(1));
        assert_eq!(duration, "1:01".to_string());
    }

    #[test]
    fn one_hour_minutes_seconds() {
        let duration = Timestamp::from(
            Duration::from_hours(1) + Duration::from_mins(1) + Duration::from_secs(1),
        );
        assert_eq!(duration, "1:01:01".to_string());
    }

    #[test]
    fn one_day_hours_minutes_seconds() {
        let duration = Timestamp::from(
            Duration::from_hours(24)
                + Duration::from_hours(1)
                + Duration::from_mins(1)
                + Duration::from_secs(1),
        );
        assert_eq!(duration, "25:01:01".to_string());
    }

    #[test]
    fn no_minutes() {
        let duration = Timestamp::from(Duration::from_hours(1) + Duration::from_secs(1));
        assert_eq!(duration, "1:00:01".to_string());
    }

    #[test]
    fn just_days() {
        let duration = Timestamp::from(Duration::from_hours(5 * 24));
        assert_eq!(duration, "120:00:00".to_string());
    }
}
