#import bevy_sprite::mesh2d_vertex_output::VertexOutput
#import bevy_sprite::mesh2d_view_bindings::globals

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var base_color_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var base_color_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var<uniform> enabled: u32;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var<uniform> time: f32;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    var offset =  vec2(0., 0.);
    if (enabled == 1u) {
        offset = vec2(time/10., 0.);
    }
    return textureSample(base_color_texture, base_color_sampler, mesh.uv + offset);
}