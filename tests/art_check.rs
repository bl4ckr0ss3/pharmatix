use pharmatix::scene3d::{self, Scene};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

#[test]
fn print_art() {
    let area = Rect::new(0, 0, 84, 30);
    for model in 0..4 {
        let mut scene = Scene::new();
        scene.model = model;
        scene.pitch = -0.3;
        scene.yaw = if model == 2 { 0.0 } else { 0.9 };
        let mut buf = Buffer::empty(area);
        scene3d::render(&mut buf, area, &scene, (0, 235, 190));
        println!("=== {} ===", scene.name());
        for y in 0..area.height {
            let mut line = String::new();
            for x in 0..area.width {
                line.push_str(buf.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
            }
            println!("{}", line.trim_end());
        }
    }
}
