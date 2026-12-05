use bevy::prelude::*;

/// Global narrative tension, in `0.0..=1.0`.
///
/// Higher values push ambient light toward red and lower its brightness.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct WorldTension(pub f32);

/// How strongly [`WorldTension`] shifts the ambient light.
#[derive(Resource, Debug, Clone)]
pub struct AtmosphereSettings {
    /// Ambient color at zero tension.
    pub base_ambient_color: Color,
    /// Reserved for a future fog response. Not read yet.
    pub base_fog_density: f32,
    /// How far tension pushes the ambient color toward red, in `0.0..=1.0`.
    pub ambient_color_sensitivity: f32,
    /// Reserved for a future fog response. Not read yet.
    pub fog_density_sensitivity: f32,
}

impl Default for AtmosphereSettings {
    fn default() -> Self {
        Self {
            base_ambient_color: Color::srgb(0.8, 0.9, 1.0),
            base_fog_density: 0.01,
            ambient_color_sensitivity: 0.5,
            fog_density_sensitivity: 0.05,
        }
    }
}

/// Shifts [`AmbientLight`] when [`WorldTension`] changes.
pub fn atmosphere_reactive_system(
    tension: Res<WorldTension>,
    settings: Res<AtmosphereSettings>,
    mut ambient_light: ResMut<AmbientLight>,
) {
    if !tension.is_changed() {
        return;
    }

    let tension_value = tension.0.clamp(0.0, 1.0);
    let base = settings.base_ambient_color.to_linear();
    let shift = tension_value * settings.ambient_color_sensitivity;

    ambient_light.color = LinearRgba::new(
        (base.red + shift * 0.3).clamp(0.0, 1.0),
        (base.green - shift * 0.2).clamp(0.0, 1.0),
        (base.blue - shift * 0.2).clamp(0.0, 1.0),
        base.alpha,
    )
    .into();
    ambient_light.brightness = 1.0 - tension_value * 0.3;
}
