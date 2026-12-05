// Field order matches bnuk_render::AuraMaterial (one uniform binding).
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct AuraMaterialUniforms {
    base_color: vec4<f32>,
    intensity: f32,
    pulse_speed: f32,
    time: f32,
    rim_power: f32,
    color_variation: f32,
    noise_scale: f32,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> aura_material: AuraMaterialUniforms;

fn noise2d(pos: vec2<f32>) -> f32 {
    return fract(sin(dot(pos, vec2<f32>(12.9898, 78.233))) * 43758.5453123);
}

fn smooth_noise(pos: vec2<f32>) -> f32 {
    let integer_pos = floor(pos);
    let fractional_pos = fract(pos);

    let a = noise2d(integer_pos);
    let b = noise2d(integer_pos + vec2<f32>(1.0, 0.0));
    let c = noise2d(integer_pos + vec2<f32>(0.0, 1.0));
    let d = noise2d(integer_pos + vec2<f32>(1.0, 1.0));

    return mix(
        mix(a, b, fractional_pos.x),
        mix(c, d, fractional_pos.x),
        fractional_pos.y
    );
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let view_dir = normalize(view.world_position - mesh.world_position.xyz);
    let normal = normalize(mesh.world_normal);
    let rim_factor = 1.0 - max(dot(view_dir, normal), 0.0);
    let rim_effect = pow(rim_factor, aura_material.rim_power);

    let pulse_rate = aura_material.pulse_speed * 2.0 * 3.14159;
    let pulse_time = aura_material.time * pulse_rate;
    let primary_pulse = sin(pulse_time) * 0.5 + 0.5;
    let secondary_pulse = sin(pulse_time * 0.7 + 1.0) * 0.3 + 0.7;
    let pulse_factor = primary_pulse * secondary_pulse;

    let noise_uv = mesh.uv * aura_material.noise_scale;
    let noise_value = smooth_noise(noise_uv + vec2<f32>(aura_material.time * 0.5));
    let color_variation = 1.0 + aura_material.color_variation *
        (sin(aura_material.time * 1.5 + noise_value * 3.14159) * 0.5 + 0.5);

    let base_intensity = aura_material.intensity * pulse_factor;
    let organic_intensity = base_intensity * rim_effect * (0.9 + 0.2 * noise_value);
    var final_color = aura_material.base_color * color_variation * organic_intensity;
    final_color.a = max(final_color.a * pow(rim_factor, 1.5), 0.1);
    return final_color;
}
