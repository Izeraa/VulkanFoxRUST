#version 450

// Textura de cor base. Primitiva sem textura recebe uma branca 1x1 no lado Rust.
layout(set = 0, binding = 0) uniform sampler2D baseColorTex;

layout(location = 0) in vec3 vNormal;
layout(location = 1) in vec2 vUv;
layout(location = 2) in vec4 vColor;

layout(location = 0) out vec4 outColor;

void main() {
    // Mesma luz do caminho de CPU (cor_sombreada em HamsterGltf.rs): Lambert + ambiente.
    float tamanho2 = dot(vNormal, vNormal);
    float difusa = 1.0;
    if (tamanho2 > 1e-12) {
        difusa = max(dot(normalize(vNormal), normalize(vec3(-0.4, 0.8, 0.6))), 0.0);
    }
    float luz = 0.42 + 0.58 * difusa;

    vec4 base = vColor * texture(baseColorTex, vUv);
    outColor = vec4(base.rgb * luz, base.a);
}
