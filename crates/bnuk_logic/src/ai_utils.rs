use bevy_ecs::system::ResMut;
use super::ai;
use super::errors::LogicError;

/// Pushes a request onto [`ai::AiRequestQueue`] and returns its id.
pub fn submit_ai_request(
    request_queue: &mut ResMut<ai::AiRequestQueue>,
    context: ai::GameContext,
    instruction: String,
) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let request_id = format!("req_{}", now.as_nanos());

    request_queue.0.push_back(ai::AiRequestContext {
        context,
        instruction,
        request_id: request_id.clone(),
        timestamp: now.as_secs(),
    });
    request_id
}

/// Pushes a JSON payload onto [`ai::AiResponseQueue`].
///
/// Invalid JSON is still queued. [`ai::poll_ai_responses`] emits an event
/// with `operations: None` and records the parse error.
pub fn simulate_ai_response(
    response_queue: &mut ResMut<ai::AiResponseQueue>,
    json_response: &str,
    request_id: &str,
) -> Result<(), LogicError> {
    let parsed_action = match ai::parse_ai_response(json_response) {
        Ok(action) => Some(action),
        Err(err) => {
            response_queue.0.push_back(ai::AiResponse {
                raw_json: json_response.to_string(),
                parsed_action: None,
                request_id: request_id.to_string(),
                error: Some(err.to_string()),
            });
            return Err(err);
        }
    };

    response_queue.0.push_back(ai::AiResponse {
        raw_json: json_response.to_string(),
        parsed_action,
        request_id: request_id.to_string(),
        error: None,
    });
    Ok(())
}
