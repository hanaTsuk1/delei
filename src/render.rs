use std::ops::Deref;

use bevy_color::ColorToComponents;
use bevy_ecs::{
    query::With,
    resource::Resource,
    system::{Res, ResMut, Single},
    world::World,
};
use bevy_math::Vec2;
use bevy_window::{PrimaryWindow, RawHandleWrapperHolder};
use bytemuck::{Pod, Zeroable};
use pollster::FutureExt;
use wgpu::{Adapter, Buffer, Device, Instance, Queue, util::DeviceExt};

use crate::{
    ui::ExtractedUiNodes,
    window::{ExtractedWindow, SurfaceData},
};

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

impl Deref for RenderQueue {
    type Target = Queue;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub fn init_render_resource(world: &mut World) -> (Instance, Adapter, Device, Queue) {
    let handle = world
        .query_filtered::<&RawHandleWrapperHolder, With<PrimaryWindow>>()
        .single_mut(world)
        .ok()
        .clone();
    init_wgpu(handle).block_on()
}

pub fn insert_render_resource(
    render_world: &mut World,
    resources: (Instance, Adapter, Device, Queue),
) {
    let (instance, adapter, device, queue) = resources;
    render_world.insert_resource(RenderInstance(instance));
    render_world.insert_resource(RenderAdapter(adapter));
    render_world.insert_resource(RenderDevice(device));
    render_world.insert_resource(RenderQueue(queue));
}

async fn init_wgpu(handle: Option<&RawHandleWrapperHolder>) -> (Instance, Adapter, Device, Queue) {
    let instance = Instance::default();
    let surface = handle.and_then(|handle| {
        let handle = handle.0.lock().unwrap();
        if let Some(handle) = handle.as_ref() {
            Some(
                instance
                    .create_surface(unsafe { handle.get_handle() })
                    .expect("Failed to create surface"),
            )
        } else {
            None
        }
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: surface.as_ref(),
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

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UiVertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
}

fn pixel_to_ndc(size: Vec2, window_size: Vec2) -> Vec2 {
    Vec2::new(
        size.x / window_size.x * 2.0 - 1.0,
        1.0 - size.y / window_size.y * 2.0,
    )
}

fn create_quad(size: Vec2, color: [f32; 4]) -> [UiVertex; 6] {
    let w = size.x;
    let h = size.y;

    [
        UiVertex {
            position: [0.0, 0.0],
            color,
        },
        UiVertex {
            position: [w, 0.0],
            color,
        },
        UiVertex {
            position: [0.0, h],
            color,
        },
        UiVertex {
            position: [w, 0.0],
            color,
        },
        UiVertex {
            position: [w, h],
            color,
        },
        UiVertex {
            position: [0.0, h],
            color,
        },
    ]
}

#[derive(Resource, Default)]
pub struct UiMeta {
    pub vertices: Vec<UiVertex>,
    pub vertex_buffer: Option<Buffer>,
}

pub fn prepare_ui(
    nodes: Res<ExtractedUiNodes>,
    mut ui_meta: ResMut<UiMeta>,
    render_device: Res<RenderDevice>,
    extracted_window: Single<&ExtractedWindow>,
) {
    ui_meta.vertices.clear();

    for node in nodes.iter() {
        ui_meta.vertices.extend(
            create_quad(node.size, node.color.to_srgba().to_f32_array()).map(|vertex| UiVertex {
                position: pixel_to_ndc(vertex.position.into(), extracted_window.size()).into(),
                ..vertex
            }),
        );
    }

    let vertex_buffer = render_device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("node vertex buffer"),
        contents: bytemuck::cast_slice(&ui_meta.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    ui_meta.vertex_buffer = Some(vertex_buffer);
}

pub fn render_ui(
    ui_meta: Res<UiMeta>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    surface_data: Single<&SurfaceData>,
    mut extracted_window: Single<&mut ExtractedWindow>,
) {
    let config = &surface_data.config;
    let Some(surface_texture) = extracted_window.surface_texture.take() else {
        return;
    };
    let Some(texture_view) = extracted_window.texture_view.take() else {
        return;
    };

    const ATTRIBUTES: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x4,
    ];

    let vertex_layout = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<UiVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRIBUTES,
    };

    let shader = render_device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("triangle_shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shaders/triangle.wgsl").into()),
    });

    let pipeline = render_device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("triangle_pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(vertex_layout)],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: config.format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });

    let mut encoder = render_device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("delei render encoder"),
    });

    {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("delei render pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &texture_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        render_pass.set_pipeline(&pipeline);
        if let Some(vertex_buffer) = &ui_meta.vertex_buffer {
            render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            render_pass.draw(0..ui_meta.vertices.len() as u32, 0..1);
        }
    }

    render_queue.submit([encoder.finish()]);
    render_queue.present(surface_texture);
}
