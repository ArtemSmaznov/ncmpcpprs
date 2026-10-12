use player::MusicPlayer;

// mod panes;
pub(crate) mod events;
pub(crate) mod player;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| MusicPlayer::new().run(terminal))?;
    Ok(())
}
