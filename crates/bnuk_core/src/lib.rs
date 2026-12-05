//! # BNUK Core
//!
//! The "Matter" (L0) layer of the Bevy Narrative Universe Kit.
//! This crate defines the fundamental data structures, attribute systems, and
//! ECS components used to represent the state of the narrative world.
//!
//! It strictly avoids dependencies on rendering or complex simulation logic,
//! focusing solely on data representation and "Attribute Mathematics".

pub mod attributes;
pub mod fine_grained_attributes;
pub mod narrative;

pub use attributes::AttributeMap;
pub use fine_grained_attributes::{
    AttributeChangeView, FineGrainedAttributeMap, FineGrainedAttributeMapBuilder,
};
pub use narrative::{NarrativeAnchor, NarrativeRole};

/// Plugin to register core components and types.
pub struct BnukCorePlugin;

impl bevy_app::Plugin for BnukCorePlugin {
    fn build(&self, app: &mut bevy_app::App) {
        app.register_type::<AttributeMap>()
            .register_type::<FineGrainedAttributeMap>()
            .register_type::<NarrativeAnchor>()
            .register_type::<NarrativeRole>();
    }
}
