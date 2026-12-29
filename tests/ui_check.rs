use pharmatix::app::{App, Screen};
use pharmatix::ui;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn render(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| ui::draw(f, app)).unwrap();
    let buf = terminal.backend().buffer().clone();
    let mut out = String::new();
    for y in 0..h {
        for x in 0..w {
            out.push_str(buf.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
        }
        out.push('\n');
    }
    out
}

#[test]
fn renders_all_screens_without_panicking() {
    let mut app = App::new();
    app.stack.push(0);
    app.stack.push(2);

    for screen in [
        Screen::Search,
        Screen::Detail,
        Screen::Interactions,
        Screen::Help,
    ] {
        app.screen = screen;
        for (w, h) in [(120, 40), (80, 24), (40, 12), (16, 6)] {
            let frame = render(&mut app, w, h);
            assert!(!frame.is_empty());
        }
    }
}

#[test]
fn search_screen_shows_scene_and_list() {
    let mut app = App::new();
    app.query = "warfarin".into();
    app.refilter();
    let frame = render(&mut app, 120, 40);
    assert!(frame.contains("PHARMATIX"));
    assert!(frame.contains("Warfarin"));
    assert!(frame.contains("3D VIEW"));
    assert!(
        frame
            .chars()
            .any(|c| c >= '\u{2800}' || "#%@*+=-:".contains(c)),
        "3D ascii art should be present"
    );
}

#[test]
fn interaction_screen_lists_pairs() {
    let mut app = App::new();
    let warfarin = app.drugs.iter().position(|d| d.id == "warfarin").unwrap();
    let aspirin = app.drugs.iter().position(|d| d.id == "aspirin").unwrap();
    app.stack.push(warfarin);
    app.stack.push(aspirin);
    app.recompute_pairs();
    app.screen = Screen::Interactions;
    let frame = render(&mut app, 120, 40);
    assert!(frame.contains("POTENTIAL INTERACTIONS"));
    assert!(frame.contains("Aspirin"));
}
