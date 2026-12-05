use bevy_ecs::prelude::*;
use bevy_reflect::Reflect;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A dynamic container for numerical attributes of an entity.
///
/// This component serves as the foundation for the "Matter" (L0) layer,
/// allowing entities to possess arbitrary properties (e.g., "greed", "mana")
/// without hardcoded fields. It supports "Attribute Mathematics" by normalizing
/// values and tracking changes.
#[derive(Component, Reflect, Default, Serialize, Deserialize, Debug, Clone)]
#[reflect(Component)]
pub struct AttributeMap {
    /// Key-value store for attributes. Keys are property names, values are normalized floats (usually 0.0 - 1.0).
    pub attributes: HashMap<String, f32>,
    /// The last tick number when any attribute was modified. Used for dirty checking optimization.
    pub last_changed_tick: u64,
}

impl AttributeMap {
    /// Creates a new, empty AttributeMap.
    pub fn new() -> Self {
        Self::default()
    }

    /// Retrieves the value of an attribute. Returns 0.0 if the attribute does not exist.
    pub fn get_attr(&self, key: &str) -> f32 {
        *self.attributes.get(key).unwrap_or(&0.0)
    }

    /// Sets the value of an attribute and updates the change tick.
    ///
    /// # Arguments
    /// * `key` - The name of the attribute.
    /// * `value` - The new value (should generally be normalized).
    /// * `current_tick` - The current simulation tick to mark this update.
    pub fn set_attr(&mut self, key: String, value: f32, current_tick: u64) {
        self.attributes.insert(key, value);
        self.last_changed_tick = current_tick;
    }

    /// Merges another AttributeMap into this one.
    ///
    /// Existing keys are overwritten by the `other` map's values.
    /// The `last_changed_tick` is updated to `current_tick`.
    pub fn merge_attrs(&mut self, other: &AttributeMap, current_tick: u64) {
        for (k, v) in &other.attributes {
            self.attributes.insert(k.clone(), *v);
        }
        self.last_changed_tick = current_tick;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attr_operations() {
        let mut map = AttributeMap::new();

        // Test Set
        map.set_attr("greed".to_string(), 0.5, 1);
        assert_eq!(map.get_attr("greed"), 0.5);
        assert_eq!(map.last_changed_tick, 1);

        // Test Get default
        assert_eq!(map.get_attr("missing"), 0.0);

        // Test Merge
        let mut other = AttributeMap::new();
        other.set_attr("mana".to_string(), 0.8, 1);
        other.set_attr("greed".to_string(), 0.9, 1); // Override

        map.merge_attrs(&other, 2);

        assert_eq!(map.get_attr("mana"), 0.8);
        assert_eq!(map.get_attr("greed"), 0.9);
        assert_eq!(map.last_changed_tick, 2);
    }
}
