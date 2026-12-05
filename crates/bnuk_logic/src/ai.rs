use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use super::errors::LogicError;
use super::events::{AiOperation, NarrativeEvent};

/// Context sent with an AI request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequestContext {
    /// Snapshot of the world the model should see.
    pub context: GameContext,
    /// Instruction for the AI.
    pub instruction: String,
    /// Unique request id.
    pub request_id: String,
    /// Unix timestamp in seconds.
    pub timestamp: u64,
}

/// Game context sent to an AI backend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameContext {
    /// Current world state name.
    pub world_state: String,
    /// Global tension, in `0.0..=1.0`.
    pub global_tension: f32,
    /// Player attributes at request time.
    pub player_attributes: std::collections::HashMap<String, f32>,
    /// Entities near the player.
    pub nearby_entities: Vec<EntityContext>,
    /// Recent narrative beats, newest last.
    pub recent_events: Vec<String>,
}

/// One nearby entity, flattened for serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityContext {
    /// Stable id string. Not a Bevy [`Entity`].
    pub id: String,
    /// Narrative role name.
    pub role: String,
    /// Attribute snapshot.
    pub attributes: std::collections::HashMap<String, f32>,
}

/// One response waiting to be turned into narrative events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    /// Raw JSON from the backend.
    pub raw_json: String,
    /// Parsed action, when JSON matched the protocol.
    pub parsed_action: Option<ParsedAiAction>,
    /// Request this response answers.
    pub request_id: String,
    /// Parse or transport error, when present.
    pub error: Option<String>,
}

/// Parsed AI action. Field names follow the BNUK JSON protocol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedAiAction {
    /// Action type. The protocol requires `"narrative_action"`.
    #[serde(rename = "type")]
    pub action_type: String,
    /// Optional target query.
    pub target_query: Option<TargetQuery>,
    /// Operations to perform.
    pub operations: Vec<AiOperation>,
    /// Spoken line, when the action includes one.
    pub dialogue: Option<String>,
    /// Optional generation metadata.
    pub meta: Option<AiActionMeta>,
}

/// Filter describing which entities an action applies to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetQuery {
    /// Component name to filter by.
    pub component: Option<String>,
    /// Attribute condition, for example `"greed > 0.8"`.
    pub with_attr: Option<String>,
    /// Spatial radius.
    pub within_radius: Option<f32>,
    /// Maximum number of matches.
    pub limit: Option<usize>,
}

/// Metadata attached to a generated action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiActionMeta {
    /// Narrative tone label.
    pub narrative_tone: Option<String>,
    /// Coherence score, in `0.0..=1.0`.
    pub coherence_score: Option<f32>,
    /// Backend generation id.
    pub generation_id: Option<String>,
}

/// Pending AI requests. A backend system should drain this queue.
#[derive(Resource, Default)]
pub struct AiRequestQueue(pub VecDeque<AiRequestContext>);

/// AI responses waiting to be converted into [`NarrativeEvent`]s.
#[derive(Resource, Default)]
pub struct AiResponseQueue(pub VecDeque<AiResponse>);

/// Drains [`AiRequestQueue`] without sending anything.
///
/// This is the hook a real backend replaces. The default plugin uses
/// [`super::ai_simulator::process_ai_requests_with_simulator`] instead.
pub fn process_ai_requests(mut request_queue: ResMut<AiRequestQueue>) {
    while let Some(request) = request_queue.0.pop_front() {
        log::debug!("dropping AI request {} (no backend registered)", request.request_id);
    }
}

/// Turns queued [`AiResponse`] values into [`NarrativeEvent::AiDirectives`].
pub fn poll_ai_responses(
    mut response_queue: ResMut<AiResponseQueue>,
    mut event_writer: EventWriter<NarrativeEvent>,
) {
    while let Some(response) = response_queue.0.pop_front() {
        match &response.parsed_action {
            Some(action) => {
                event_writer.send(NarrativeEvent::AiDirectives {
                    raw_instruction: response.raw_json.clone(),
                    target_filter: Vec::new(),
                    operations: Some(action.operations.clone()),
                });
                if let Some(dialogue) = &action.dialogue {
                    log::info!("AI dialogue: {dialogue}");
                }
            }
            None => {
                if !response.raw_json.is_empty() {
                    event_writer.send(NarrativeEvent::AiDirectives {
                        raw_instruction: response.raw_json.clone(),
                        target_filter: Vec::new(),
                        operations: None,
                    });
                }
                if let Some(error) = &response.error {
                    log::warn!("AI response error: {error}");
                }
            }
        }
    }
}

/// Parses a JSON action and checks that `type` is `narrative_action`.
pub fn parse_ai_response(json_str: &str) -> Result<ParsedAiAction, LogicError> {
    let parsed: ParsedAiAction =
        serde_json::from_str(json_str).map_err(|e| LogicError::JsonParseError {
            source: e,
            json: json_str.to_string(),
        })?;

    if parsed.action_type != "narrative_action" {
        return Err(LogicError::InvalidActionType {
            found: parsed.action_type,
            expected: "narrative_action".to_string(),
        });
    }

    Ok(parsed)
}

/// Placeholder world snapshot. Real games should query the [`World`] they pass in.
pub fn build_game_context(
    _world: &World,
    _player_entity: Entity,
) -> Result<GameContext, LogicError> {
    Ok(GameContext {
        world_state: "default".to_string(),
        global_tension: 0.5,
        player_attributes: std::collections::HashMap::new(),
        nearby_entities: Vec::new(),
        recent_events: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_narrative_action() {
        let json = r#"{
            "type": "narrative_action",
            "operations": [{ "op": "modify_attr", "key": "health", "value": -10.0 }],
            "dialogue": "由于你的贪婪，天罚降临。"
        }"#;
        let action = parse_ai_response(json).unwrap();
        assert_eq!(action.action_type, "narrative_action");
        assert_eq!(action.operations.len(), 1);
        assert_eq!(action.operations[0].op, "modify_attr");
        assert_eq!(action.operations[0].key.as_deref(), Some("health"));
        assert_eq!(action.operations[0].value, Some(-10.0));
        assert_eq!(
            action.dialogue.as_deref(),
            Some("由于你的贪婪，天罚降临。")
        );
    }

    #[test]
    fn rejects_unknown_action_type() {
        let json = r#"{ "type": "other", "operations": [] }"#;
        let err = parse_ai_response(json).unwrap_err();
        assert!(matches!(err, LogicError::InvalidActionType { .. }));
    }
}
