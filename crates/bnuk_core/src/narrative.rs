use bevy_ecs::prelude::*;
use bevy_reflect::Reflect;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Defines the role of a narrative entity within the story world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub enum NarrativeRole {
    #[default]
    Prop,
    NPC,
    Protagonist,
}

/// A marker component that anchors an entity to the narrative system.
///
/// This component identifies an entity as a significant node in the story graph,
/// capable of receiving narrative directions and participating in events.
#[derive(Component, Reflect, Serialize, Deserialize, Debug, Clone)]
#[reflect(Component)]
pub struct NarrativeAnchor {
    /// Unique identifier for narrative consistency across sessions/saves.
    #[reflect(ignore)]
    pub uuid: Uuid,
    /// The narrative role played by this entity.
    pub role_type: NarrativeRole,
    /// The radius within which this entity can trigger or interact with narrative events.
    pub interaction_radius: f32,
}

impl Default for NarrativeAnchor {
    fn default() -> Self {
        Self {
            uuid: Uuid::new_v4(),
            role_type: NarrativeRole::Prop,
            interaction_radius: 1.0,
        }
    }
}

impl NarrativeAnchor {
    /// Creates a new NarrativeAnchor with specific parameters.
    pub fn new(role: NarrativeRole, radius: f32) -> Self {
        Self {
            uuid: Uuid::new_v4(),
            role_type: role,
            interaction_radius: radius,
        }
    }
}
