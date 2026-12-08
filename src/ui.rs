use std::ops::{Deref, DerefMut};

use bevy_app::{App, Plugin, PostUpdate};
use bevy_color::Color;
use bevy_ecs::{
    component::Component,
    resource::Resource,
    system::{Query, ResMut},
};
use bevy_extract::{Extract, ExtractSchedule};
use bevy_math::Vec2;

use crate::RenderApp;

#[derive(Component)]
#[require(ComputedNode, BackgroundColor)]
pub struct Node {
    pub width: Val,
    pub height: Val,
}

impl Node {
    pub const DEFAULT: Self = Self {
        width: Val::Auto,
        height: Val::Auto,
    };
}

impl Default for Node {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub enum Val {
    Auto,
    Px(f32),
}

#[derive(Component)]
pub struct BackgroundColor(pub Color);

impl BackgroundColor {
    pub const DEFAULT: Self = Self(Color::NONE);
}

impl Default for BackgroundColor {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Component)]
pub struct ComputedNode {
    size: Vec2,
}

impl ComputedNode {
    pub const DEFAULT: Self = Self { size: Vec2::ZERO };
}

impl Default for ComputedNode {
    fn default() -> Self {
        Self::DEFAULT
    }
}

fn ui_layout(mut nodes: Query<(&Node, &mut ComputedNode)>) {
    for (node, mut computed) in &mut nodes {
        computed.size = Vec2::new(
            match node.width {
                Val::Px(value) => value,
                Val::Auto => 0.0,
            },
            match node.height {
                Val::Px(value) => value,
                Val::Auto => 0.0,
            },
        );
    }
}

#[derive(Component)]
pub struct ExtractedUiNode {
    pub size: Vec2,
    pub color: Color,
}

#[derive(Resource, Default)]
pub struct ExtractedUiNodes(Vec<ExtractedUiNode>);

impl Deref for ExtractedUiNodes {
    type Target = Vec<ExtractedUiNode>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ExtractedUiNodes {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

fn extract_ui_nodes(
    mut extracted_ui_nodes: ResMut<ExtractedUiNodes>,
    nodes: Extract<Query<(&ComputedNode, &BackgroundColor)>>,
) {
    extracted_ui_nodes.clear();
    for (computed_node, bg_color) in &nodes {
        extracted_ui_nodes.push(ExtractedUiNode {
            size: computed_node.size,
            color: bg_color.0,
        });
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, ui_layout);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.init_resource::<ExtractedUiNodes>();
            render_app.add_systems(ExtractSchedule, extract_ui_nodes);
        }
    }
}
