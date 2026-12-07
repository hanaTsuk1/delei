use bevy_app::Plugin;
use bevy_ecs::{
    entity::Entity,
    system::{Commands, Query, RunSystemOnce},
};
use bevy_window::Window;

use crate::SyncToRenderWorld;

#[derive(Default)]
pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, app: &mut bevy_app::App) {
        let _ = app.world_mut().run_system_once(
            |windows: Query<(Entity, &Window)>, mut commands: Commands| {
                for (entity, _window) in windows {
                    commands.entity(entity).insert(SyncToRenderWorld::default());
                }
            },
        );
    }
}
