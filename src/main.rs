use player::MusicPlayer;

pub(crate) mod events;
pub(crate) mod panes;
pub(crate) mod player;
pub(crate) mod time_formats;
pub(crate) mod ui;
pub(crate) mod widgets;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| MusicPlayer::new().run(terminal))?;
    Ok(())
}
