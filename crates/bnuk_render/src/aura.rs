use bevy::prelude::*;
use bevy::render::render_resource::ShaderRef;

/// Pulsing aura whose uniforms are filled from an [`bnuk_core::AttributeMap`].
///
/// Every field shares bind-group binding 0, in this declaration order, so the
/// buffer matches `assets/shaders/aura_material.wgsl`.
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct AuraMaterial {
    /// Base color, usually derived from a mood attribute.
    #[uniform(0)]
    pub base_color: LinearRgba,
    /// Strength of the aura, in `0.0..=1.0`.
    #[uniform(0)]
    pub intensity: f32,
    /// Pulse speed multiplier. `1.0` is the shader's default rate.
    #[uniform(0)]
    pub pulse_speed: f32,
    /// Animation clock in seconds. [`update_aura_time`] advances this.
    #[uniform(0)]
    pub time: f32,
    /// Exponent of the rim term. Higher values make a sharper edge.
    #[uniform(0)]
    pub rim_power: f32,
    /// How far noise may push the color, in `0.0..=1.0`.
    #[uniform(0)]
    pub color_variation: f32,
    /// Spatial frequency of the noise term.
    #[uniform(0)]
    pub noise_scale: f32,
}

impl Default for AuraMaterial {
    fn default() -> Self {
        Self {
            base_color: LinearRgba::new(0.3, 0.6, 1.0, 0.8),
            intensity: 0.5,
            pulse_speed: 1.0,
            time: 0.0,
            rim_power: 2.0,
            color_variation: 0.2,
            noise_scale: 5.0,
        }
    }
}

impl Material for AuraMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/aura_material.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// Maps two attribute keys onto an [`AuraMaterial`].
#[derive(Component, Debug, Clone)]
pub struct AuraVisualization {
    /// Attribute that drives [`AuraMaterial::intensity`].
    pub intensity_attribute: String,
    /// Attribute that drives [`AuraMaterial::base_color`].
    pub color_attribute: String,
    /// Multiplier applied after the intensity attribute is read.
    pub base_intensity: f32,
    /// When false, the material is left unchanged.
    pub visible: bool,
    /// Intensities below this become zero.
    pub min_intensity: f32,
    /// Cap applied after [`Self::base_intensity`].
    pub max_intensity: f32,
    /// Added to the pulse speed in proportion to intensity.
    pub pulse_speed_multiplier: f32,
}

impl Default for AuraVisualization {
    fn default() -> Self {
        Self {
            intensity_attribute: "energy".to_string(),
            color_attribute: "mood".to_string(),
            base_intensity: 1.0,
            visible: true,
            min_intensity: 0.1,
            max_intensity: 1.0,
            pulse_speed_multiplier: 1.5,
        }
    }
}

impl AuraVisualization {
    /// Visualization bound to `energy` and `mood`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Visualization whose intensity reads `attribute_name`.
    pub fn for_attribute(attribute_name: &str) -> Self {
        Self {
            intensity_attribute: attribute_name.to_string(),
            ..Default::default()
        }
    }

    /// Visualization with explicit intensity and color attributes.
    pub fn with_color_mapping(intensity_attr: &str, color_attr: &str) -> Self {
        Self {
            intensity_attribute: intensity_attr.to_string(),
            color_attribute: color_attr.to_string(),
            ..Default::default()
        }
    }
}

/// Writes attribute values into each entity's [`AuraMaterial`].
pub fn update_aura_materials_from_attributes(
    query: Query<(
        &bnuk_core::AttributeMap,
        &AuraVisualization,
        &MeshMaterial3d<AuraMaterial>,
    )>,
    mut materials: ResMut<Assets<AuraMaterial>>,
) {
    for (attribute_map, aura_config, mesh_material) in &query {
        if !aura_config.visible {
            continue;
        }
        let Some(material) = materials.get_mut(&mesh_material.0) else {
            continue;
        };

        let raw_intensity = attribute_map.get_attr(&aura_config.intensity_attribute);
        let clamped_intensity = raw_intensity.clamp(0.0, 1.0);
        let effective_intensity = if clamped_intensity < aura_config.min_intensity {
            0.0
        } else {
            clamped_intensity * aura_config.base_intensity
        }
        .min(aura_config.max_intensity);

        material.intensity = effective_intensity;
        material.base_color = mood_to_color(attribute_map.get_attr(&aura_config.color_attribute));
        material.pulse_speed = 0.5 + effective_intensity * aura_config.pulse_speed_multiplier;
    }
}

/// Advances [`AuraMaterial::time`] on every material asset.
pub fn update_aura_time(mut materials: ResMut<Assets<AuraMaterial>>, time: Res<Time>) {
    let delta = time.delta_secs();
    for (_, material) in materials.iter_mut() {
        material.time += delta;
    }
}

/// Spawns a sphere with an attribute map and an aura material.
pub fn spawn_entity_with_aura(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<AuraMaterial>,
    position: Vec3,
    attribute_map: bnuk_core::AttributeMap,
    aura_config: Option<AuraVisualization>,
) -> Entity {
    let material = materials.add(AuraMaterial::default());
    let aura_config = aura_config.unwrap_or_default();
    commands
        .spawn((
            Mesh3d(meshes.add(Sphere::new(0.5).mesh().ico(4).unwrap())),
            MeshMaterial3d(material),
            Transform::from_translation(position),
            attribute_map,
            aura_config,
        ))
        .id()
}

/// Maps a mood value in `0.0..=1.0` from cool colors through green to warm colors.
fn mood_to_color(mood: f32) -> LinearRgba {
    let mood = mood.clamp(0.0, 1.0);

    if mood < 0.3 {
        let t = mood / 0.3;
        LinearRgba::new(0.3 + t * 0.2, 0.4, 0.8 - t * 0.3, 0.8)
    } else if mood < 0.7 {
        let t = (mood - 0.3) / 0.4;
        LinearRgba::new(0.2, 0.5 + t * 0.3, 0.5 - t * 0.2, 0.8)
    } else {
        let t = (mood - 0.7) / 0.3;
        LinearRgba::new(0.8 + t * 0.2, 0.6 - t * 0.3, 0.2, 0.8)
    }
}
