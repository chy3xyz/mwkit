//! Demo showcasing the BNUK (Bevy Narrative Universe Kit) three-layer architecture.
//!
//! This example demonstrates how the three layers work together:
//! 1. **Core (Matter)**: Data structures and attribute systems
//! 2. **Logic (Nature)**: Narrative events and AI integration
//! 3. **Render (Form)**: Visual feedback and atmosphere rendering
//!
//! ## Key Concepts Demonstrated:
//! - `AttributeMap`: Dynamic attribute container
//! - `NarrativeEvent`: Event-driven narrative system
//! - `AuraMaterial`: Attribute-driven visual feedback
//! - `WorldTension`: Global narrative state affecting rendering

use bevy::prelude::*;
use bnuk_core::{AttributeMap, NarrativeAnchor, NarrativeRole};
use bnuk_logic::{AiOperation, BnukLogicPlugin, NarrativeEvent, ai_utils};
use bnuk_render::{AuraMaterial, AuraVisualization, BnukRenderPlugin, WorldTension};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // Add BNUK plugins for all three layers
        .add_plugins(bnuk_core::BnukCorePlugin)
        .add_plugins(BnukLogicPlugin)
        .add_plugins(BnukRenderPlugin)
        // Add our example systems
        .add_systems(Startup, setup_scene)
        .add_systems(Update, keyboard_controls)
        .add_systems(
            Update,
            handle_attribute_changes.after(bnuk_logic::events::handle_attribute_events),
        )
        .run();
}

/// System to set up the demonstration scene.
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut aura_materials: ResMut<Assets<AuraMaterial>>,
) {
    // Spawn a camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-3.0, 3.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Spawn directional light
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Create protagonist entity with narrative components
    let mut protagonist_attrs = AttributeMap::new();
    protagonist_attrs.set_attr("energy".to_string(), 0.7, 0);
    protagonist_attrs.set_attr("mood".to_string(), 0.5, 0);
    protagonist_attrs.set_attr("wisdom".to_string(), 0.8, 0);

    commands.spawn((
        // Visual components
        Mesh3d(meshes.add(Sphere::new(0.5).mesh().ico(4).unwrap())),
        MeshMaterial3d(aura_materials.add(AuraMaterial::default())),
        Transform::from_translation(Vec3::new(-1.5, 0.5, 0.0)),
        // BNUK Core components
        protagonist_attrs,
        NarrativeAnchor::new(NarrativeRole::Protagonist, 3.0),
        // BNUK Render components
        AuraVisualization::with_color_mapping("energy", "mood"),
        // Add name for display
        Name::new("Protagonist"),
    ));

    // Create NPC entity with different attributes
    let mut npc_attrs = AttributeMap::new();
    npc_attrs.set_attr("energy".to_string(), 0.3, 0);
    npc_attrs.set_attr("mood".to_string(), 0.9, 0);
    npc_attrs.set_attr("hostility".to_string(), 0.2, 0);

    commands.spawn((
        // Visual components
        Mesh3d(meshes.add(Cuboid::new(0.8, 0.8, 0.8).mesh())),
        MeshMaterial3d(aura_materials.add(AuraMaterial::default())),
        Transform::from_translation(Vec3::new(1.5, 0.5, 0.0)),
        // BNUK Core components
        npc_attrs,
        NarrativeAnchor::new(NarrativeRole::NPC, 2.0),
        // BNUK Render components
        AuraVisualization::for_attribute("hostility"),
        // Add name for display
        Name::new("NPC"),
    ));

    // Spawn a floor
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 0.1, 10.0).mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.3, 0.2),
            ..default()
        })),
        Transform::from_translation(Vec3::new(0.0, -0.5, 0.0)),
        Name::new("Floor"),
    ));

    // Initialize world tension
    commands.insert_resource(WorldTension(0.3));

    // Add UI instructions
    commands.spawn((
        Text::new(
            "BNUK Narrative Demo\n\n\
            Controls:\n\
            - E: Increase energy\n\
            - D: Decrease energy\n\
            - M: Increase mood\n\
            - N: Decrease mood\n\
            - T: Increase world tension\n\
            - R: Reset world tension\n\
            - SPACE: Trigger narrative event\n\
            - ESC: Quit\n\n\
            Observe how attributes affect visualization\n\
            and how world tension affects atmosphere.",
        ),
        TextFont {
            font_size: 18.0,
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

/// Logs narrative events after the logic layer has applied attribute changes.
fn handle_attribute_changes(
    mut event_reader: EventReader<NarrativeEvent>,
    query: Query<(&Name, &AttributeMap)>,
) {
    for event in event_reader.read() {
        match event {
            NarrativeEvent::AttributeShift {
                target,
                attr,
                delta,
                reason,
            } => {
                if let Ok((name, attribute_map)) = query.get(*target) {
                    println!(
                        "Narrative Event: {}'s {} changed by {:.2} (now {:.2}) - {}",
                        name,
                        attr,
                        delta,
                        attribute_map.get_attr(attr),
                        reason.as_deref().unwrap_or("no reason given")
                    );
                }
            }
            NarrativeEvent::WorldStateTransition {
                new_state,
                intensity,
                description,
            } => {
                println!(
                    "World State Transition: {} (intensity: {:.2}) - {}",
                    new_state,
                    intensity,
                    description.as_deref().unwrap_or("no description")
                );
            }
            NarrativeEvent::AiDirectives {
                raw_instruction,
                target_filter,
                operations,
            } => {
                println!(
                    "AI Directives: '{}' (targets: {}, operations: {})",
                    raw_instruction,
                    target_filter.len(),
                    operations
                        .as_ref()
                        .map_or(0, |ops: &Vec<AiOperation>| ops.len())
                );
            }
        }
    }
}

/// System to handle keyboard controls for demonstration.
fn keyboard_controls(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut event_writer: EventWriter<NarrativeEvent>,
    query: Query<Entity, With<NarrativeAnchor>>,
    mut tension: ResMut<WorldTension>,
    mut request_queue: ResMut<bnuk_logic::ai::AiRequestQueue>,
) {
    // Get the first entity with NarrativeAnchor (for demo purposes)
    let target_entity = query.iter().next();

    if let Some(entity) = target_entity {
        // Energy controls
        if keyboard_input.just_pressed(KeyCode::KeyE) {
            event_writer.send(NarrativeEvent::AttributeShift {
                target: entity,
                attr: "energy".to_string(),
                delta: 0.1,
                reason: Some("Player increased energy".to_string()),
            });
        }

        if keyboard_input.just_pressed(KeyCode::KeyD) {
            event_writer.send(NarrativeEvent::AttributeShift {
                target: entity,
                attr: "energy".to_string(),
                delta: -0.1,
                reason: Some("Player decreased energy".to_string()),
            });
        }

        // Mood controls
        if keyboard_input.just_pressed(KeyCode::KeyM) {
            event_writer.send(NarrativeEvent::AttributeShift {
                target: entity,
                attr: "mood".to_string(),
                delta: 0.1,
                reason: Some("Player improved mood".to_string()),
            });
        }

        if keyboard_input.just_pressed(KeyCode::KeyN) {
            event_writer.send(NarrativeEvent::AttributeShift {
                target: entity,
                attr: "mood".to_string(),
                delta: -0.1,
                reason: Some("Player worsened mood".to_string()),
            });
        }

        // World tension controls
        if keyboard_input.just_pressed(KeyCode::KeyT) {
            tension.0 = (tension.0 + 0.1).min(1.0);
            println!("World tension increased to: {:.2}", tension.0);

            event_writer.send(NarrativeEvent::WorldStateTransition {
                new_state: "rising_tension".to_string(),
                intensity: tension.0,
                description: Some("Player increased world tension".to_string()),
            });
        }

        if keyboard_input.just_pressed(KeyCode::KeyR) {
            tension.0 = 0.0;
            println!("World tension reset to: 0.0");

            event_writer.send(NarrativeEvent::WorldStateTransition {
                new_state: "calm".to_string(),
                intensity: 0.0,
                description: Some("Player reset world tension".to_string()),
            });
        }

        // Trigger AI narrative event
        if keyboard_input.just_pressed(KeyCode::Space) {
            // Use AI request queue instead of hardcoded response
            println!("Submitting AI request for narrative guidance...");

            // In a real implementation, we would build proper game context
            // For demonstration, use a simple context
            use bnuk_logic::ai;
            use std::collections::HashMap;

            let game_context = ai::GameContext {
                world_state: "normal".to_string(),
                global_tension: tension.0,
                player_attributes: {
                    let mut attrs = HashMap::new();
                    attrs.insert("energy".to_string(), 0.5);
                    attrs.insert("mood".to_string(), 0.5);
                    attrs.insert("wisdom".to_string(), 0.5);
                    attrs
                },
                nearby_entities: vec![],
                recent_events: vec!["Player requested AI guidance".to_string()],
            };

            // Submit AI request
            let request_id = ai_utils::submit_ai_request(
                &mut request_queue,
                game_context,
                "The hero faces a moral dilemma. What should happen next in the story?".to_string(),
            );

            println!("AI request submitted with ID: {}", request_id);
        }
    }

    if keyboard_input.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}
