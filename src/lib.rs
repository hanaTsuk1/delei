mod render;
mod window;

use bevy_app::{App, AppLabel, Plugin};
use bevy_ecs::schedule::{IntoScheduleConfigs, Schedule, ScheduleLabel, SystemSet};
use bevy_extract::{ExtractPlugin, SubEntity, SyncToSubWorld};

use crate::{render::init_render_resource, window::WindowPlugin};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, AppLabel, Default)]
pub struct RenderApp;

pub type SyncToRenderWorld = SyncToSubWorld<RenderApp>;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, ScheduleLabel)]
pub struct Render;

pub type RenderEntity = SubEntity<RenderApp>;

#[derive(Debug, Hash, PartialEq, Eq, Clone, SystemSet)]
pub enum RenderSystems {
    ExtractCommands,
    Queue,
    Prepare,
    Render,
    Cleanup,
    PostCleanup,
}

impl Render {
    pub fn base_schedule() -> Schedule {
        use RenderSystems::*;

        let mut schedule = Schedule::new(Self);

        schedule.configure_sets(
            (
                ExtractCommands,
                Queue,
                Prepare,
                Render,
                Cleanup,
                PostCleanup,
            )
                .chain_weak(),
        );

        schedule
    }
}

#[derive(Default)]
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        init_render_resource(app.world_mut());
        app.add_plugins(ExtractPlugin::<RenderApp>::new(
            |_, _| {},
            Render::base_schedule,
            Render.intern(),
            RenderSystems::ExtractCommands.intern(),
            RenderSystems::PostCleanup.intern(),
        ));
        app.add_plugins(WindowPlugin);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.update_schedule = Some(Render.intern());
        }
    }
}
