# WolfStormGLTF

Importador Rust de glTF 2.0 e GLB usado pelo Hamster. O build dos modos `3D`
(camadas 1–150) e `3DMAX`/`200L` (camadas 1–200) compila e empacota
`libwolfstorm_gltf.so` em `Libraries/BackEnd`. O modo `2D` (151–200) não
depende da biblioteca.

## Uso na WolfStorm

```c
static body3d(scene)
    htmlATT(.id = "scene_view"),
    WF3D_GLTF_SOURCE("Libraries/models/cena.glb"),
END
```

`WolfTranslate` grava `asset_format=gltf2` e `asset_file` no elemento
`body3d`. No runtime, o Hamster resolve o caminho relativo à pasta do
executável, importa a cena e desenha os triângulos Vulkan dentro da área do
elemento. Caminhos absolutos também são aceitos.

## Cobertura desta primeira versão

- Aceita `.gltf` com buffers externos ou embutidos e `.glb`.
- Percorre a cena padrão (ou a primeira cena) e aplica transformações dos nós.
- Importa primitivas triangulares, índices, posições, normais, UV0 e fator de
  cor base PBR. Gera normais quando ausentes.
- Desenha uma projeção oblíqua simples, limitada ao retângulo de `body3d`, pelo
  pipeline Vulkan existente. A projeção ainda não usa câmera configurável,
  depth buffer nem iluminação física.
- Texturas, animação, skinning, morph targets, linhas/pontos e seleção entre
  cenas ainda não são renderizados.
- Erro ou ausência da biblioteca/asset é recuperável: a UI continua e o
  diagnóstico aparece no stderr.

Dependência Rust: crate `gltf` 1.4.1. O build precisa de Cargo e acesso ao
cache/crates.io na primeira compilação.
