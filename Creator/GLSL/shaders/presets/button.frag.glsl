#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;
layout(push_constant) uniform Push { vec2 screen_size; float hover; float pressed; } pc;
layout(set = 0, binding = 0) uniform texture2D u_texture;
layout(set = 0, binding = 1) uniform sampler u_texture_sampler;
void main() {
    vec4 base_color = texture(sampler2D(u_texture, u_texture_sampler), v_uv);
    vec3 final_color = base_color.rgb;
    final_color = mix(final_color, final_color * 1.1, pc.hover);
    final_color = mix(final_color, final_color * 0.9, pc.pressed);
    out_color = vec4(final_color, base_color.a) * v_color;
}
