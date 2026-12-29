use std::time::{Duration, Instant};

use pharmatix::app::App;
use pharmatix::ui;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event;

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();
    let mut last = Instant::now();
    let frame = Duration::from_millis(33);

    loop {
        terminal.draw(|f| ui::draw(f, &mut app))?;

        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.1);
        last = now;
        app.tick(dt);

        if event::poll(frame)?
            && let event::Event::Key(key) = event::read()?
        {
            app.on_key(key);
        }

        if app.quit {
            break;
        }
    }
    Ok(())
}
