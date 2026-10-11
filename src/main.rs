use player::MusicPlayer;

// mod panes;
mod events;
mod player;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| MusicPlayer::default().run(terminal))?;
    Ok(())
}
