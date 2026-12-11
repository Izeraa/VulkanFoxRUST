#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;
layout(set = 0, binding = 0) uniform texture2D u_texture;
layout(set = 0, binding = 1) uniform sampler u_texture_sampler;
layout(push_constant) uniform Push { vec2 screen_size; float opacity; float fit_mode; } pc;
void main() {
    vec4 tex_color = texture(sampler2D(u_texture, u_texture_sampler), v_uv);
    out_color = tex_color * v_color * vec4(1.0, 1.0, 1.0, pc.opacity);
}
