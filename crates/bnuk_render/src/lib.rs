//! # BNUK Render
//!
//! The "Form" (L2) layer of the Bevy Narrative Universe Kit.
//! Visual feedback for narrative state: atmosphere driven by [`WorldTension`],
//! and an aura material driven by [`bnuk_core::AttributeMap`].
//!
//! This crate depends on `bnuk_core` only. Wire it to `bnuk_logic` in the app
//! that owns both plugins.

use bevy::prelude::*;

mod atmosphere;
mod aura;

pub use atmosphere::{AtmosphereSettings, WorldTension, atmosphere_reactive_system};
pub use aura::{
    AuraMaterial, AuraVisualization, spawn_entity_with_aura,
    update_aura_materials_from_attributes, update_aura_time,
};

/// Plugin for the BNUK Render layer.
pub struct BnukRenderPlugin;

impl Plugin for BnukRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldTension>()
            .init_resource::<AtmosphereSettings>()
            .add_plugins(MaterialPlugin::<AuraMaterial>::default())
            .add_systems(
                Update,
                (
                    atmosphere_reactive_system,
                    update_aura_materials_from_attributes,
                    update_aura_time,
                ),
            );
    }
}
