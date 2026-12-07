use std::ops::Deref;

use bevy_ecs::{query::With, resource::Resource, world::World};
use bevy_window::{PrimaryWindow, RawHandleWrapperHolder, ThreadLockedRawWindowHandleWrapper};
use pollster::FutureExt;
use wgpu::{Adapter, Device, Instance, Queue};

#[derive(Resource)]
pub struct RenderInstance(Instance);

impl Deref for RenderInstance {
    type Target = Instance;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Resource)]
pub struct RenderAdapter(Adapter);

impl Deref for RenderAdapter {
    type Target = Adapter;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Resource)]
pub struct RenderDevice(Device);

impl Deref for RenderDevice {
    type Target = Device;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Resource)]
pub struct RenderQueue(Queue);

pub fn init_render_resource(world: &mut World) {
    let handle = world
        .query_filtered::<&RawHandleWrapperHolder, With<PrimaryWindow>>()
        .single_mut(world)
        .unwrap()
        .clone();
    let handle = handle.0.lock().unwrap();
    let handle = unsafe { handle.as_ref().unwrap().get_handle() };
    let (instance, adapter, device, queue) = init_wgpu(handle).block_on();
    world.insert_resource(RenderInstance(instance));
    world.insert_resource(RenderAdapter(adapter));
    world.insert_resource(RenderDevice(device));
    world.insert_resource(RenderQueue(queue));
}

async fn init_wgpu(
    handle: ThreadLockedRawWindowHandleWrapper,
) -> (Instance, Adapter, Device, Queue) {
    let instance = Instance::default();
    let surface = instance
        .create_surface(handle)
        .expect("Failed to create surface");
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        })
        .await
        .expect("Failed to find an appropriate adapter");

    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("delei device"),
            ..Default::default()
        })
        .await
        .expect("Failed to create device");

    (instance, adapter, device, queue)
}
