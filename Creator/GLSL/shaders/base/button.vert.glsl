// Por enquanto, usa o mesmo vertex shader base
#version 450
layout(location = 0) in vec2 in_pos;
layout(location = 1) in vec2 in_uv;
layout(location = 2) in vec4 in_color;
layout(location = 0) out vec2 v_uv;
layout(location = 1) out vec4 v_color;
layout(push_constant) uniform Push { vec2 screen_size; float hover; float pressed; } pc;
void main() {
    v_uv = in_uv; v_color = in_color;
    vec2 ndc = (in_pos / pc.screen_size) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
}
