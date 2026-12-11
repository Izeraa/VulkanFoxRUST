#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;
layout(set = 0, binding = 0) uniform texture2D u_atlas;
layout(set = 0, binding = 1) uniform sampler u_atlas_sampler;
void main() {
    float alpha = texture(sampler2D(u_atlas, u_atlas_sampler), v_uv).r;
    float edge = smoothstep(0.4, 0.6, alpha);
    out_color = vec4(v_color.rgb, v_color.a * edge);
}
