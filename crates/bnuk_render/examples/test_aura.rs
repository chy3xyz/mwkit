//! Test example demonstrating the AuraMaterial functionality.
//!
//! This example shows how to use the aura visualization system:
//! 1. Creating entities with AttributeMap
//! 2. Applying AuraMaterial with AuraVisualization
//! 3. Showing dynamic aura changes based on attributes

use bevy::prelude::*;
use bnuk_core::AttributeMap;
use bnuk_render::{AuraMaterial, AuraVisualization, BnukRenderPlugin, WorldTension};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BnukRenderPlugin)
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (update_attributes, rotate_camera))
        .run();
}

/// Set up the test scene with aura entities
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut aura_materials: ResMut<Assets<AuraMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Light
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Entity 1: High energy, moderate mood
    let mut attrs1 = AttributeMap::new();
    attrs1.set_attr("energy".to_string(), 0.8, 0);
    attrs1.set_attr("mood".to_string(), 0.5, 0);

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.5).mesh().ico(4).unwrap())),
        MeshMaterial3d(aura_materials.add(AuraMaterial::default())),
        Transform::from_translation(Vec3::new(-2.0, 0.5, 0.0)),
        attrs1,
        AuraVisualization::with_color_mapping("energy", "mood"),
        Name::new("Entity 1 (High Energy)"),
    ));

    // Entity 2: Low energy, high mood
    let mut attrs2 = AttributeMap::new();
    attrs2.set_attr("energy".to_string(), 0.3, 0);
    attrs2.set_attr("mood".to_string(), 0.9, 0);

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.8, 0.8, 0.8).mesh())),
        MeshMaterial3d(aura_materials.add(AuraMaterial::default())),
        Transform::from_translation(Vec3::new(2.0, 0.5, 0.0)),
        attrs2,
        AuraVisualization::with_color_mapping("energy", "mood"),
        Name::new("Entity 2 (Low Energy)"),
    ));

    // Entity 3: Fluctuating attribute for demonstration
    let mut attrs3 = AttributeMap::new();
    attrs3.set_attr("energy".to_string(), 0.5, 0);
    attrs3.set_attr("mood".to_string(), 0.7, 0);
    attrs3.set_attr("special".to_string(), 0.5, 0);

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 0.2).mesh())),
        MeshMaterial3d(aura_materials.add(AuraMaterial::default())),
        Transform::from_translation(Vec3::new(0.0, 0.5, 2.0)),
        attrs3,
        AuraVisualization::for_attribute("special"),
        Name::new("Entity 3 (Special Attribute)"),
    ));

    // Floor
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 0.1, 10.0).mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.3, 0.2),
            ..default()
        })),
        Transform::from_translation(Vec3::new(0.0, -0.5, 0.0)),
    ));

    // Initialize world tension
    commands.insert_resource(WorldTension(0.3));

    // Info text
    commands.spawn((
        Text::new(
            "Aura Material Test\n\n\
            - Left sphere: High energy (0.8), moderate mood (0.5)\n\
            - Right cube: Low energy (0.3), high mood (0.9)\n\
            - Middle plane: Special attribute (fluctuating)\n\n\
            Observe:\n\
            - Aura intensity depends on 'energy' attribute\n\
            - Aura color depends on 'mood' attribute\n\
            - Pulsing animation based on intensity\n\
            - World tension affects ambient light",
        ),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
}

/// System to update attributes over time for demonstration
fn update_attributes(time: Res<Time>, mut query: Query<&mut AttributeMap>) {
    let elapsed = time.elapsed_secs();

    for mut attribute_map in &mut query {
        // Fluctuate the "special" attribute on entity 3
        if let Some(_) = attribute_map.attributes.get("special") {
            let value = 0.5 + 0.3 * (elapsed * 1.5).sin();
            attribute_map.set_attr("special".to_string(), value, 0);
        }

        // Slight fluctuations to show dynamic updates
        if let Some(&energy) = attribute_map.attributes.get("energy") {
            let new_energy = (energy + 0.001 * (elapsed * 0.5).sin()).clamp(0.0, 1.0);
            attribute_map.set_attr("energy".to_string(), new_energy, 0);
        }

        if let Some(&mood) = attribute_map.attributes.get("mood") {
            let new_mood = (mood + 0.0005 * (elapsed * 0.3).sin()).clamp(0.0, 1.0);
            attribute_map.set_attr("mood".to_string(), new_mood, 0);
        }
    }
}

/// Simple camera rotation for better viewing
fn rotate_camera(time: Res<Time>, mut query: Query<&mut Transform, With<Camera3d>>) {
    let elapsed = time.elapsed_secs();
    for mut transform in &mut query {
        let radius = 10.0;
        let angle = elapsed * 0.1;
        let x = radius * angle.sin();
        let z = radius * angle.cos();
        *transform = Transform::from_xyz(x, 5.0, z).looking_at(Vec3::ZERO, Vec3::Y);
    }
}
