use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use super::ai;
use super::events::AiOperation;

/// Knobs for the in-process AI stand-in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSimulatorConfig {
    /// Documented delay. The simulator still answers in the same frame.
    pub response_delay_secs: f32,
    /// Fraction of requests that return a parsed action, in `0.0..=1.0`.
    pub success_rate: f32,
    /// When set, simulator decisions are written at info level.
    pub debug_logging: bool,
}

impl Default for AiSimulatorConfig {
    fn default() -> Self {
        Self {
            response_delay_secs: 1.0,
            success_rate: 0.9,
            debug_logging: false,
        }
    }
}

/// Rule-based stand-in for an external language model.
#[derive(Resource)]
pub struct AiSimulator {
    /// Simulator configuration.
    pub config: AiSimulatorConfig,
    /// How many requests this simulator has seen.
    pub request_counter: u64,
    /// Responses reused for an identical instruction string.
    pub response_cache: HashMap<u64, ai::AiResponse>,
}

impl AiSimulator {
    /// Creates a simulator with the given config.
    pub fn new(config: AiSimulatorConfig) -> Self {
        Self {
            config,
            request_counter: 0,
            response_cache: HashMap::new(),
        }
    }

    /// Builds a response for `request_context` without leaving the process.
    pub fn process_request(
        &mut self,
        request_context: &ai::AiRequestContext,
    ) -> Option<ai::AiResponse> {
        self.request_counter += 1;

        if self.config.debug_logging {
            log::info!(
                "AI simulator request #{}: {}",
                self.request_counter,
                request_context.instruction
            );
        }

        let instruction_hash = hash_instruction(&request_context.instruction);
        if let Some(cached) = self.response_cache.get(&instruction_hash) {
            let mut response = cached.clone();
            response.request_id = request_context.request_id.clone();
            return Some(response);
        }

        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        request_context.request_id.hash(&mut hasher);
        self.request_counter.hash(&mut hasher);
        let random_value = ((hasher.finish() % 1000) as f32) / 1000.0;
        if random_value >= self.config.success_rate {
            if self.config.debug_logging {
                log::info!("AI simulator: simulated failure");
            }
            return Some(ai::AiResponse {
                raw_json: "{}".to_string(),
                parsed_action: None,
                request_id: request_context.request_id.clone(),
                error: Some("Simulated AI service failure".to_string()),
            });
        }

        let response = simulated_response(request_context);
        self.response_cache
            .insert(instruction_hash, response.clone());
        Some(response)
    }
}

impl Default for AiSimulator {
    fn default() -> Self {
        Self::new(AiSimulatorConfig::default())
    }
}

/// Plugin that inserts a default [`AiSimulator`].
///
/// [`super::BnukLogicPlugin`] already inserts one. Add this plugin only when
/// the logic plugin is not in use.
pub struct AiSimulatorPlugin;

impl bevy_app::Plugin for AiSimulatorPlugin {
    fn build(&self, app: &mut bevy_app::App) {
        app.init_resource::<AiSimulator>();
    }
}

/// Drains [`ai::AiRequestQueue`] through [`AiSimulator`] and enqueues responses.
pub fn process_ai_requests_with_simulator(
    mut request_queue: ResMut<ai::AiRequestQueue>,
    mut response_queue: ResMut<ai::AiResponseQueue>,
    mut ai_simulator: ResMut<AiSimulator>,
) {
    while let Some(request) = request_queue.0.pop_front() {
        if let Some(response) = ai_simulator.process_request(&request) {
            response_queue.0.push_back(response);
        }
    }
}

fn hash_instruction(instruction: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    instruction.hash(&mut hasher);
    hasher.finish()
}

fn simulated_response(request_context: &ai::AiRequestContext) -> ai::AiResponse {
    let instruction_lower = request_context.instruction.to_lowercase();

    let (operations, dialogue) = if instruction_lower.contains("energy") {
        (
            vec![modify_attr("energy", 0.2)],
            Some("You feel a surge of energy!".to_string()),
        )
    } else if instruction_lower.contains("mood") || instruction_lower.contains("happy") {
        (
            vec![modify_attr("mood", 0.3)],
            Some("A wave of happiness washes over you.".to_string()),
        )
    } else if instruction_lower.contains("danger") || instruction_lower.contains("fear") {
        (
            vec![modify_attr("fear", 0.4), modify_attr("alertness", 0.3)],
            Some("You sense danger nearby. Stay alert!".to_string()),
        )
    } else {
        (
            vec![modify_attr("wisdom", 0.1)],
            Some("You gain new insight from the experience.".to_string()),
        )
    };

    let parsed_action = ai::ParsedAiAction {
        action_type: "narrative_action".to_string(),
        target_query: None,
        operations: operations.clone(),
        dialogue: dialogue.clone(),
        meta: None,
    };
    let response_json = serde_json::json!({
        "type": "narrative_action",
        "operations": operations,
        "dialogue": dialogue
    });

    ai::AiResponse {
        raw_json: response_json.to_string(),
        parsed_action: Some(parsed_action),
        request_id: request_context.request_id.clone(),
        error: None,
    }
}

fn modify_attr(key: &str, value: f32) -> AiOperation {
    AiOperation {
        op: "modify_attr".to_string(),
        key: Some(key.to_string()),
        value: Some(value),
        effect_id: None,
        text: None,
        duration: None,
    }
}
