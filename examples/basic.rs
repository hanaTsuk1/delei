use bevy_a11y::AccessibilityPlugin;
use bevy_app::{App, Startup};
use bevy_ecs::world::World;
use bevy_input::InputPlugin;
use bevy_window::WindowPlugin;
use bevy_winit::WinitPlugin;
use delei::{BackgroundColor, Color, Node, RenderPlugin, Val};

fn main() {
    App::new()
        .add_plugins((
            AccessibilityPlugin::default(),
            InputPlugin::default(),
            WindowPlugin::default(),
            WinitPlugin::default(),
            RenderPlugin::default(),
        ))
        .add_systems(Startup, ui)
        .run();
}

fn ui(world: &mut World) {
    world.spawn((
        Node {
            width: Val::Px(200.),
            height: Val::Px(200.),
        },
        BackgroundColor(Color::srgb(1., 0., 0.)),
    ));
}
