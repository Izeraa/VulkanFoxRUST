#version 450

// Mesmo layout de GltfVertex: pos3, normal3, uv2, cor4 (48 bytes).
layout(location = 0) in vec3 inPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec2 inUv;
layout(location = 3) in vec4 inColor;

// view * proj, coluna-major (igual a Mat4::m do Hamster).
layout(push_constant) uniform Push {
    mat4 vp;
} pc;

layout(location = 0) out vec3 vNormal;
layout(location = 1) out vec2 vUv;
layout(location = 2) out vec4 vColor;

void main() {
    gl_Position = pc.vp * vec4(inPos, 1.0);
    vNormal = inNormal;
    vUv = inUv;
    vColor = inColor;
}
