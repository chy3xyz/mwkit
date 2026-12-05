use bevy_ecs::prelude::*;
use bnuk_core::AttributeMap;
use serde::{Deserialize, Serialize};

/// Event bus for narrative system communication.
///
/// Events stay decoupled from the systems that react to them so narrative
/// beats can be composed without a direct call graph.
#[derive(Event, Debug, Clone)]
pub enum NarrativeEvent {
    /// Attribute change event for an entity.
    AttributeShift {
        /// Target entity whose attribute is changing.
        target: Entity,
        /// Attribute name (for example `"greed"` or `"mana"`).
        attr: String,
        /// Change amount. May be positive or negative.
        delta: f32,
        /// Optional narrative context for the change.
        reason: Option<String>,
    },
    /// World state transition event.
    WorldStateTransition {
        /// New world state identifier (for example `"dark_forest"`).
        new_state: String,
        /// Intensity of the transition, in `0.0..=1.0`.
        intensity: f32,
        /// Optional description of the transition.
        description: Option<String>,
    },
    /// AI-generated directives.
    AiDirectives {
        /// Raw instruction text from the AI payload.
        raw_instruction: String,
        /// Entities the directive applies to. Empty until a target query is resolved.
        target_filter: Vec<Entity>,
        /// Parsed operations, when the payload was valid.
        operations: Option<Vec<AiOperation>>,
    },
}

/// One operation inside an AI action payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiOperation {
    /// Operation type, such as `"modify_attr"` or `"spawn_effect"`.
    pub op: String,
    /// Target attribute key for `modify_attr`.
    #[serde(default)]
    pub key: Option<String>,
    /// Numeric value for the operation.
    #[serde(default)]
    pub value: Option<f32>,
    /// Effect identifier for `spawn_effect`.
    #[serde(default)]
    pub effect_id: Option<String>,
    /// Dialogue text for `trigger_dialogue`.
    #[serde(default)]
    pub text: Option<String>,
    /// Duration in seconds.
    #[serde(default)]
    pub duration: Option<f32>,
}

/// Applies [`NarrativeEvent::AttributeShift`] onto [`AttributeMap`] components.
pub fn handle_attribute_events(
    mut events: EventReader<NarrativeEvent>,
    mut query: Query<&mut AttributeMap>,
) {
    for event in events.read() {
        if let NarrativeEvent::AttributeShift {
            target,
            attr,
            delta,
            ..
        } = event
        {
            if let Ok(mut attribute_map) = query.get_mut(*target) {
                // Tick tracking is left to the caller until a shared tick resource exists.
                let current_tick = 0;
                let current_value = attribute_map.get_attr(attr.as_str());
                let new_value = (current_value + delta).clamp(0.0, 1.0);
                attribute_map.set_attr(attr.clone(), new_value, current_tick);
            }
        }
    }
}

/// Records [`NarrativeEvent::WorldStateTransition`] for downstream systems.
///
/// The logic layer does not own render resources. Consumers such as
/// `bnuk_render::WorldTension` should read this event themselves.
pub fn handle_world_state_events(mut events: EventReader<NarrativeEvent>) {
    for event in events.read() {
        if let NarrativeEvent::WorldStateTransition {
            new_state,
            intensity,
            description,
        } = event
        {
            log::debug!(
                "world state -> {new_state} (intensity {intensity}): {}",
                description.as_deref().unwrap_or("")
            );
        }
    }
}
