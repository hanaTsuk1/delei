use bevy_app::Plugin;
use bevy_ecs::{
    component::Component,
    entity::Entity,
    query::Has,
    schedule::IntoScheduleConfigs,
    system::{Commands, Query, Res, RunSystemOnce},
};
use bevy_extract::{Extract, ExtractSchedule};
use bevy_math::Vec2;
use bevy_window::{RawHandleWrapper, Window};
use wgpu::{Surface, SurfaceConfiguration, SurfaceTexture, TextureView};

use crate::{
    Render, RenderApp, RenderEntity, SyncToRenderWorld,
    render::{RenderAdapter, RenderDevice, RenderInstance},
};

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

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .add_systems(ExtractSchedule, extract_windows)
                .add_systems(Render, (create_surfaces, prepare_windows).chain());
        }
    }
}

#[derive(Component, Default)]
pub struct ExtractedWindow {
    width: u32,
    height: u32,
    pub surface_texture: Option<SurfaceTexture>,
    pub texture_view: Option<TextureView>,
}

impl ExtractedWindow {
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width as f32, self.height as f32)
    }
}

fn extract_windows(
    windows: Extract<Query<(RenderEntity, &Window, &RawHandleWrapper)>>,
    extracted_windows: Query<&ExtractedWindow>,
    mut commands: Commands,
) {
    for (render_entity, window, handle) in &windows {
        if extracted_windows.get(render_entity).is_ok() {
            continue;
        }
        let (new_width, new_height) = (
            window.resolution.physical_width().max(1),
            window.resolution.physical_height().max(1),
        );
        commands.entity(render_entity).insert((
            ExtractedWindow {
                width: new_width,
                height: new_height,
                ..Default::default()
            },
            handle.clone(),
        ));
    }
}

#[derive(Component)]
pub struct SurfaceData {
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration,
}

fn create_surfaces(
    windows: Query<(
        Entity,
        &ExtractedWindow,
        &RawHandleWrapper,
        Has<SurfaceData>,
    )>,
    render_instance: Res<RenderInstance>,
    render_adapter: Res<RenderAdapter>,
    render_device: Res<RenderDevice>,
    mut commands: Commands,
) {
    for (entity, extracted_window, handle, has) in windows {
        if has {
            continue;
        }
        let ExtractedWindow { width, height, .. } = extracted_window;
        let target = unsafe { handle.get_handle() };
        let surface = render_instance
            .create_surface(target)
            .expect("failed to create surface");
        let capabilities = surface.get_capabilities(&render_adapter);
        let format = capabilities.formats[0];
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: *width,
            height: *height,
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&render_device, &config);
        commands
            .entity(entity)
            .insert(SurfaceData { surface, config });
    }
}

fn prepare_windows(windows: Query<(&mut ExtractedWindow, &SurfaceData)>) {
    for (mut extracted_window, surface_data) in windows {
        let surface_texture = match surface_data.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            _ => continue,
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        extracted_window.surface_texture = Some(surface_texture);
        extracted_window.texture_view = Some(view);
    }
}
