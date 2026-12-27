pub(crate) mod playlists;
pub(crate) mod queue;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Command,
    Select,
}
