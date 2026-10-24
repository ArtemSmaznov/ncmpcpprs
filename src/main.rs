use player::MusicPlayer;

mod events;
mod panes;
mod player;
mod time_formats;
mod ui;
mod widgets;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| MusicPlayer::new().run(terminal))?;
    Ok(())
}
