use iced::{Application, Settings};
mod gui;

fn main() -> iced::Result {
    let mut settings = Settings::default();
    settings.window.size = (800, 600);
    gui::PasswordTrackerApp::run(settings)
}
