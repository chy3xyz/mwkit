use bevy_ecs::entity::Entity;
use thiserror::Error;

/// Errors that can occur in the BNUK Logic layer.
#[derive(Error, Debug)]
pub enum LogicError {
    /// JSON parsing error.
    #[error("Failed to parse JSON: {source}. JSON: {json}")]
    JsonParseError {
        /// Underlying serde error.
        source: serde_json::Error,
        /// The JSON text that failed to parse.
        json: String,
    },

    /// Invalid AI action type.
    #[error("Invalid AI action type: expected '{expected}', found '{found}'")]
    InvalidActionType {
        /// Type field present in the payload.
        found: String,
        /// Type field the protocol requires.
        expected: String,
    },

    /// Entity not found.
    #[error("Entity not found: {entity:?}")]
    EntityNotFound {
        /// The missing entity.
        entity: Entity,
    },

    /// Attribute not found.
    #[error("Attribute '{attribute}' not found on entity {entity:?}")]
    AttributeNotFound {
        /// Entity that was queried.
        entity: Entity,
        /// Attribute key that was missing.
        attribute: String,
    },

    /// AI service error.
    #[error("AI service error: {message}")]
    AiServiceError {
        /// Description from the service or simulator.
        message: String,
    },

    /// Invalid target query.
    #[error("Invalid target query: {reason}")]
    InvalidTargetQuery {
        /// Why the query was rejected.
        reason: String,
    },
}
