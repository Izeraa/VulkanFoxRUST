#version 450
// mesh3d.vert — vértice 3D do VulkanFox.
// Layout idêntico ao VfoxGltfVertex (libwolfstorm_gltf): pos3 | normal3 | uv2 | cor4.
// push constant: MVP = proj * view * model (coluna-major, ver Hamster_Camera.h)
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec3 in_normal;
layout(location = 2) in vec2 in_uv;
layout(location = 3) in vec4 in_color;

layout(push_constant) uniform PC {
    mat4 mvp;
} pc;

layout(location = 0) out vec4 v_color;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec2 v_uv;

void main() {
    gl_Position = pc.mvp * vec4(in_pos, 1.0);
    v_color  = in_color;
    v_normal = in_normal;   // ainda sem luz; pronto para flat/toon
    v_uv     = in_uv;       // pronto para textura
}
