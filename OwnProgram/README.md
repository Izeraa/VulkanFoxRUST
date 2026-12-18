# OwnProgram

Programa próprio do VulkanFox: um visualizador de 3D para criar os
presets do EagleHeart a partir de um ângulo, e registrar animações
em SVG em camadas.

A animação não nasce aqui. Ela pode ser feita no Blender e passar
por este programa para ele registrar os SVG de cada quadro. No
futuro o OwnProgram entra no editor (3DMAX); por enquanto é uma
peça separada que funciona sozinha.

## Como funciona

- Lê um modelo OBJ (o Blender exporta OBJ).
- Gira a câmera para o ângulo do preset (`yaw` e `pitch`).
- Registra um SVG onde cada grupo do modelo vira uma layer
  nomeada: `<g id="body">`, `<g id="face">`, e assim por diante —
  para trocar uma camada (o sorriso, a iluminação) sem renderizar
  o personagem inteiro de novo.
- Com `--frames`, cada quadro da animação vira um SVG em camadas,
  prontos para guardar na pasta do sujeito no Filebox.

## Uso

```bash
rustc --edition=2021 OwnProgram/OwnProgram.rs -o ownprogram

# Um preset, num ângulo:
./ownprogram OwnProgram/examples/cube.obj cube.svg 30 20

# Uma animação vinda do Blender, quadro a quadro:
./ownprogram --frames quadro1.obj quadro2.obj --out alice_walk 0 10
```

## Estado

Primeiro degrau funcionando como peça separada: OBJ, ângulo do
preset, SVG em camadas nomeadas e quadros de animação. PNG, glTF/
FBX diretos e a entrada no editor são degraus seguintes.
