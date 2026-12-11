#version 450
// unlit.frag — cor do vértice × textura de cor base + luz direcional.
// A normal chega em espaço de objeto; os modelos atuais já vêm em espaço de
// mundo (o importador aplica as transformações de nó), então ela serve como
// normal de mundo.
layout(set = 0, binding = 0) uniform texture2D u_texture;
layout(set = 0, binding = 1) uniform sampler u_texture_sampler;

layout(location = 0) in vec4 v_color;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec2 v_uv;

layout(location = 0) out vec4 out_color;

void main() {
    // Primitivas sem textura recebem uma textura branca 1×1, então a
    // multiplicação some e sobra só a cor do vértice.
    vec4 base = v_color * texture(sampler2D(u_texture, u_texture_sampler), v_uv);

    vec3 n = normalize(v_normal);
    vec3 luz = normalize(vec3(-0.4, 0.8, 0.6));
    float difusa = max(dot(n, luz), 0.0);
    float intensidade = 0.42 + 0.58 * difusa;

    out_color = vec4(base.rgb * intensidade, 1.0);   // 3D opaco
}
