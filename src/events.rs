use crossterm::event;
use mpd::Status;

pub(crate) enum Event {
    Input(event::KeyEvent),
    Playback(Status),
}
