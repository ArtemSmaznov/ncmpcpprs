use crossterm::event;

pub(crate) enum Event {
    Input(event::KeyEvent),
    Progress(f64),
}
