use app::App;

mod app;
mod config;
mod events;
mod tabs;
mod time_formats;
mod ui;
mod widgets;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| App::new().run(terminal))?;
    Ok(())
}
