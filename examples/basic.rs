use bevy_a11y::AccessibilityPlugin;
use bevy_app::App;
use bevy_input::InputPlugin;
use bevy_window::WindowPlugin;
use bevy_winit::WinitPlugin;
use delei::RenderPlugin;

fn main() {
    App::new()
        .add_plugins((
            AccessibilityPlugin::default(),
            InputPlugin::default(),
            WindowPlugin::default(),
            WinitPlugin::default(),
            RenderPlugin::default(),
        ))
        .run();
}
