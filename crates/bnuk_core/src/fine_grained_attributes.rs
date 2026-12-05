//! # Fine-Grained Attribute System
//!
//! This module extends the core `AttributeMap` with fine-grained dirty checking capabilities
//! for the "Matter" (L0) layer of the Bevy Narrative Universe Kit (BNUK).
//!
//! ## Features
//! - **Per-attribute change tracking**: Track when individual attributes were last modified
//! - **Efficient change queries**: Quickly determine which attributes have changed since a given tick
//! - **Batched operations**: Optimize multiple attribute updates
//! - **Backward compatibility**: Seamless integration with existing `AttributeMap` API
//!
//! ## Design Philosophy
//! The fine-grained attribute system maintains the "Matter" layer principles:
//! 1. Data-only, no rendering dependencies
//! 2. ECS-friendly component design
//! 3. Performance-optimized for frequent attribute updates
//! 4. Minimal overhead over base `AttributeMap`

use bevy_ecs::prelude::*;
use bevy_reflect::Reflect;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Enhanced attribute map with fine-grained dirty checking
///
/// This component extends the base `AttributeMap` with per-attribute change tracking,
/// allowing systems to efficiently query which specific attributes have changed
/// without scanning all attributes.
#[derive(Component, Reflect, Serialize, Deserialize, Debug, Clone)]
#[reflect(Component)]
pub struct FineGrainedAttributeMap {
    /// Base attribute storage
    #[serde(flatten)]
    pub base: super::attributes::AttributeMap,

    /// Per-attribute change tracking
    /// Maps attribute names to the last tick they were modified
    pub attribute_changed_ticks: HashMap<String, u64>,

    /// Current simulation tick (managed externally, e.g., by a resource)
    #[serde(skip)]
    pub current_tick: u64,
}

impl Default for FineGrainedAttributeMap {
    fn default() -> Self {
        Self {
            base: super::attributes::AttributeMap::new(),
            attribute_changed_ticks: HashMap::new(),
            current_tick: 0,
        }
    }
}

impl FineGrainedAttributeMap {
    /// Create a new fine-grained attribute map
    pub fn new() -> Self {
        Self::default()
    }

    /// Create from an existing base attribute map
    ///
    /// All attributes in the base map will be marked as changed at tick 0
    pub fn from_base(base: super::attributes::AttributeMap) -> Self {
        let mut attribute_changed_ticks = HashMap::new();

        // Mark all existing attributes as changed at tick 0
        for key in base.attributes.keys() {
            attribute_changed_ticks.insert(key.clone(), 0);
        }

        Self {
            base,
            attribute_changed_ticks,
            current_tick: 0,
        }
    }

    /// Set an attribute value with fine-grained change tracking
    ///
    /// # Arguments
    /// * `key` - The name of the attribute
    /// * `value` - The new value (should generally be normalized to 0.0-1.0)
    /// * `reason` - Optional context for the change (for debugging/logging)
    ///
    /// # Returns
    /// The previous value of the attribute, or 0.0 if it didn't exist
    pub fn set_attr_fine_grained(
        &mut self,
        key: String,
        value: f32,
        reason: Option<String>,
    ) -> f32 {
        let old_value = self.base.get_attr(&key);

        // Update the base attribute map
        self.base.set_attr(key.clone(), value, self.current_tick);

        // Track per-attribute dirty state
        self.attribute_changed_ticks
            .insert(key.clone(), self.current_tick);

        // Log the change if a reason was provided
        if let Some(reason) = reason {
            log::debug!(
                "attribute '{key}' {old_value} -> {value} at tick {}: {reason}",
                self.current_tick
            );
        }

        old_value
    }

    /// Get the last change tick for a specific attribute
    ///
    /// Returns `None` if the attribute has never been set
    pub fn get_attribute_changed_tick(&self, key: &str) -> Option<u64> {
        self.attribute_changed_ticks.get(key).copied()
    }

    /// Check if a specific attribute has changed since the given tick
    ///
    /// Returns `false` if the attribute doesn't exist or hasn't changed since the tick
    pub fn attribute_changed_since(&self, key: &str, since_tick: u64) -> bool {
        self.get_attribute_changed_tick(key)
            .map(|tick| tick > since_tick)
            .unwrap_or(false)
    }

    /// Get all attributes that have changed since the given tick
    ///
    /// This is more efficient than checking each attribute individually when
    /// you need to know about multiple changes.
    pub fn get_changed_attributes_since(&self, since_tick: u64) -> Vec<String> {
        self.attribute_changed_ticks
            .iter()
            .filter_map(|(attr, &tick)| {
                if tick > since_tick {
                    Some(attr.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Update multiple attributes in batch
    ///
    /// More efficient than setting attributes individually when you need to
    /// update several at once.
    pub fn batch_set_attributes<I, S>(&mut self, updates: I)
    where
        I: IntoIterator<Item = (String, f32, Option<S>)>,
        S: ToString,
    {
        for (key, value, reason) in updates {
            let reason_str = reason.map(|r| r.to_string());
            self.set_attr_fine_grained(key, value, reason_str);
        }
    }

    /// Add a value to an attribute (with change tracking)
    ///
    /// Convenience method for modifying attributes relative to their current value
    pub fn add_to_attr(&mut self, key: String, delta: f32, reason: Option<String>) -> f32 {
        let current = self.base.get_attr(&key);
        let new_value = (current + delta).clamp(0.0, 1.0);
        self.set_attr_fine_grained(key, new_value, reason)
    }

    /// Multiply an attribute by a factor (with change tracking)
    ///
    /// Convenience method for scaling attributes
    pub fn multiply_attr(&mut self, key: String, factor: f32, reason: Option<String>) -> f32 {
        let current = self.base.get_attr(&key);
        let new_value = (current * factor).clamp(0.0, 1.0);
        self.set_attr_fine_grained(key, new_value, reason)
    }

    /// Update the current simulation tick
    ///
    /// This should be called by an external system (e.g., a tick resource)
    /// before processing attribute changes for a new frame/tick.
    pub fn update_tick(&mut self, new_tick: u64) {
        self.current_tick = new_tick;
    }

    /// Get the current simulation tick
    pub fn get_current_tick(&self) -> u64 {
        self.current_tick
    }

    /// Merge another fine-grained attribute map into this one
    ///
    /// Attributes from `other` overwrite attributes in `self`.
    /// Change ticks are preserved from the source with the later timestamp.
    pub fn merge_fine_grained(&mut self, other: &FineGrainedAttributeMap) {
        // Merge base attributes
        self.base.merge_attrs(&other.base, self.current_tick);

        // Merge change tracking (take the latest tick for each attribute)
        for (attr, tick) in &other.attribute_changed_ticks {
            self.attribute_changed_ticks
                .entry(attr.clone())
                .and_modify(|existing| {
                    if *tick > *existing {
                        *existing = *tick;
                    }
                })
                .or_insert(*tick);
        }
    }

    /// Convert to the base AttributeMap (losing fine-grained tracking)
    pub fn to_base_map(&self) -> super::attributes::AttributeMap {
        self.base.clone()
    }

    /// Get a read-only view of changed attributes since last tick
    ///
    /// Useful for systems that only need to know what changed recently
    pub fn get_recent_changes(&self, last_processed_tick: u64) -> AttributeChangeView<'_> {
        AttributeChangeView {
            map: self,
            since_tick: last_processed_tick,
        }
    }
}

/// Read-only view of attribute changes since a specific tick
pub struct AttributeChangeView<'a> {
    map: &'a FineGrainedAttributeMap,
    since_tick: u64,
}

impl<'a> AttributeChangeView<'a> {
    /// Check if any attributes have changed since the view was created
    pub fn has_changes(&self) -> bool {
        self.map
            .attribute_changed_ticks
            .values()
            .any(|&tick| tick > self.since_tick)
    }

    /// Get iterator over changed attributes
    pub fn iter(&self) -> Vec<(&'a str, f32, u64)> {
        self.map
            .attribute_changed_ticks
            .iter()
            .filter_map(|(attr, &tick)| {
                if tick > self.since_tick {
                    let value = self.map.base.get_attr(attr);
                    Some((attr.as_str(), value, tick))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Get the most recent change tick among all changed attributes
    pub fn get_most_recent_tick(&self) -> Option<u64> {
        self.map
            .attribute_changed_ticks
            .values()
            .filter(|&&tick| tick > self.since_tick)
            .max()
            .copied()
    }
}

/// System for incrementing the simulation tick on all fine-grained attribute maps
pub fn increment_attribute_ticks_system(mut query: Query<&mut FineGrainedAttributeMap>) {
    for mut attribute_map in &mut query {
        attribute_map.current_tick += 1;
    }
}

/// System that processes attribute changes and logs them
///
/// This is an example system showing how to use fine-grained change tracking.
/// In a real application, you would replace the logging with actual game logic.
pub fn process_attribute_changes_system(
    query: Query<(&FineGrainedAttributeMap, &super::narrative::NarrativeAnchor)>,
    mut last_processed_tick: Local<u64>,
) {
    let current_tick = *last_processed_tick;

    for (attribute_map, anchor) in &query {
        let changes = attribute_map.get_recent_changes(current_tick);

        if changes.has_changes() {
            log::debug!(
                "role {:?} attribute changes since tick {current_tick}",
                anchor.role_type
            );
            for (attr_name, value, changed_tick) in changes.iter() {
                log::debug!("  {attr_name}: {value} (tick {changed_tick})");
            }
        }
    }

    // Update the last processed tick to the current maximum
    *last_processed_tick = query
        .iter()
        .flat_map(|(map, _)| map.attribute_changed_ticks.values())
        .max()
        .copied()
        .unwrap_or(current_tick);
}

/// Convenience builder for fine-grained attribute maps
#[derive(Default)]
pub struct FineGrainedAttributeMapBuilder {
    attributes: HashMap<String, f32>,
    initial_tick: u64,
}

impl FineGrainedAttributeMapBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the initial tick value
    pub fn with_initial_tick(mut self, tick: u64) -> Self {
        self.initial_tick = tick;
        self
    }

    /// Add an attribute with initial value
    pub fn with_attribute(mut self, name: &str, value: f32) -> Self {
        self.attributes.insert(name.to_string(), value);
        self
    }

    /// Build the fine-grained attribute map
    pub fn build(self) -> FineGrainedAttributeMap {
        let mut base = super::attributes::AttributeMap::new();
        let mut attribute_changed_ticks = HashMap::new();

        // Set all attributes at the initial tick
        for (key, value) in self.attributes {
            base.set_attr(key.clone(), value, self.initial_tick);
            attribute_changed_ticks.insert(key, self.initial_tick);
        }

        FineGrainedAttributeMap {
            base,
            attribute_changed_ticks,
            current_tick: self.initial_tick,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fine_grained_attribute_tracking() {
        let mut map = FineGrainedAttributeMap::new();
        map.current_tick = 1;

        // Set an attribute
        map.set_attr_fine_grained("test".to_string(), 0.5, None);

        assert_eq!(map.base.get_attr("test"), 0.5);
        assert_eq!(map.get_attribute_changed_tick("test"), Some(1));
        assert!(map.attribute_changed_since("test", 0));
        assert!(!map.attribute_changed_since("test", 1));
    }

    #[test]
    fn test_changed_attributes_query() {
        let mut map = FineGrainedAttributeMap::new();
        map.current_tick = 1;

        // Set some attributes
        map.set_attr_fine_grained("energy".to_string(), 0.8, None);
        map.set_attr_fine_grained("mood".to_string(), 0.6, None);

        // Update tick and change one attribute
        map.current_tick = 2;
        map.set_attr_fine_grained("energy".to_string(), 0.9, None);

        // Query changes since tick 1
        let changed = map.get_changed_attributes_since(1);
        assert_eq!(changed, vec!["energy"]); // Only energy changed since tick 1

        // Query changes since tick 0
        let changed = map.get_changed_attributes_since(0);
        assert!(changed.contains(&"energy".to_string()));
        assert!(changed.contains(&"mood".to_string()));
    }

    #[test]
    fn test_batch_operations() {
        let mut map = FineGrainedAttributeMap::new();
        map.current_tick = 1;

        // Batch set attributes
        let updates = vec![
            ("energy".to_string(), 0.7, Some("initial setup")),
            ("mood".to_string(), 0.5, Some("initial setup")),
            ("wisdom".to_string(), 0.9, Some("initial setup")),
        ];

        map.batch_set_attributes(updates);

        assert_eq!(map.base.get_attr("energy"), 0.7);
        assert_eq!(map.base.get_attr("mood"), 0.5);
        assert_eq!(map.base.get_attr("wisdom"), 0.9);

        // All should be marked as changed at tick 1
        assert_eq!(map.get_attribute_changed_tick("energy"), Some(1));
        assert_eq!(map.get_attribute_changed_tick("mood"), Some(1));
        assert_eq!(map.get_attribute_changed_tick("wisdom"), Some(1));
    }

    #[test]
    fn test_attribute_operations() {
        let mut map = FineGrainedAttributeMap::new();
        map.current_tick = 1;

        // Set initial value
        map.set_attr_fine_grained("energy".to_string(), 0.5, None);

        // Add to attribute
        map.current_tick = 2;
        let old_value = map.add_to_attr("energy".to_string(), 0.2, Some("recovered energy"));
        assert_eq!(old_value, 0.5);
        assert_eq!(map.base.get_attr("energy"), 0.7);
        assert_eq!(map.get_attribute_changed_tick("energy"), Some(2));

        // Multiply attribute
        map.current_tick = 3;
        map.multiply_attr("energy".to_string(), 0.5, Some("energy drain"));
        assert_eq!(map.base.get_attr("energy"), 0.35);
        assert_eq!(map.get_attribute_changed_tick("energy"), Some(3));
    }

    #[test]
    fn test_merge_operations() {
        let mut map1 = FineGrainedAttributeMap::new();
        map1.current_tick = 1;
        map1.set_attr_fine_grained("energy".to_string(), 0.8, None);
        map1.set_attr_fine_grained("mood".to_string(), 0.6, None);

        let mut map2 = FineGrainedAttributeMap::new();
        map2.current_tick = 2;
        map2.set_attr_fine_grained("energy".to_string(), 0.9, None); // Override
        map2.set_attr_fine_grained("wisdom".to_string(), 0.7, None); // New

        // Merge map2 into map1
        map1.merge_fine_grained(&map2);

        // Check values
        assert_eq!(map1.base.get_attr("energy"), 0.9); // Overridden
        assert_eq!(map1.base.get_attr("mood"), 0.6); // Unchanged
        assert_eq!(map1.base.get_attr("wisdom"), 0.7); // Added

        // Check change ticks (energy should have tick 2 from map2)
        assert_eq!(map1.get_attribute_changed_tick("energy"), Some(2));
        assert_eq!(map1.get_attribute_changed_tick("mood"), Some(1));
        assert_eq!(map1.get_attribute_changed_tick("wisdom"), Some(2));
    }

    #[test]
    fn test_builder_pattern() {
        let map = FineGrainedAttributeMapBuilder::new()
            .with_initial_tick(5)
            .with_attribute("energy", 0.8)
            .with_attribute("mood", 0.6)
            .with_attribute("wisdom", 0.9)
            .build();

        assert_eq!(map.base.get_attr("energy"), 0.8);
        assert_eq!(map.base.get_attr("mood"), 0.6);
        assert_eq!(map.base.get_attr("wisdom"), 0.9);
        assert_eq!(map.get_attribute_changed_tick("energy"), Some(5));
        assert_eq!(map.get_attribute_changed_tick("mood"), Some(5));
        assert_eq!(map.get_attribute_changed_tick("wisdom"), Some(5));
        assert_eq!(map.current_tick, 5);
    }
}
