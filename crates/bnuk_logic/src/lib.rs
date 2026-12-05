//! # BNUK Logic
//!
//! The "Nature" (L1) layer of the Bevy Narrative Universe Kit.
//! This crate handles narrative logic, the event bus, and a local AI simulator.
//! It does not talk to an external model.
//!
//! ## Modules
//! - [`events`]: narrative event bus and the systems that apply those events
//! - [`ai`]: request and response queues, plus the JSON action protocol
//! - [`ai_simulator`]: in-process stand-in for an LLM
//! - [`errors`]: error type for protocol parsing

pub mod ai;
pub mod ai_simulator;
pub mod ai_utils;
pub mod errors;
pub mod events;

pub use ai_simulator::{AiSimulator, AiSimulatorConfig, AiSimulatorPlugin};
pub use ai_utils::{simulate_ai_response, submit_ai_request};
pub use errors::LogicError;
pub use events::{AiOperation, NarrativeEvent};

use bevy_app::{Plugin, Update};

/// Plugin for the BNUK Logic layer.
///
/// Registers narrative events, the AI queues, and the local simulator.
/// Swap [`ai_simulator::process_ai_requests_with_simulator`] for a real
/// backend system when an external model is available.
pub struct BnukLogicPlugin;

impl Plugin for BnukLogicPlugin {
    fn build(&self, app: &mut bevy_app::App) {
        app.add_event::<NarrativeEvent>()
            .init_resource::<ai::AiRequestQueue>()
            .init_resource::<ai::AiResponseQueue>()
            .init_resource::<AiSimulator>()
            .add_systems(
                Update,
                (
                    events::handle_attribute_events,
                    events::handle_world_state_events,
                    ai::poll_ai_responses,
                    ai_simulator::process_ai_requests_with_simulator,
                ),
            );
    }
}
