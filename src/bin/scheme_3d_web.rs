use macroquad::window::Conf;
use scheme_3d::{build_macroquad_module, run_web_hot_reload_loop, PRELUDE_SCM};

fn main() {
    let conf = Conf {
        window_title: "scheme_3d Web Dev".to_string(),
        window_width: 1280,
        window_height: 720,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    };
    macroquad::Window::from_config(
        conf,
        run_web_hot_reload_loop(PRELUDE_SCM, build_macroquad_module, Vec::new()),
    );
}
