# Pastas dos modos 3D e 3DMAX

O SpiderWeb é peça dos modos **3D**. Ele não entra no pacote 2D.

Hoje os modos 3D e 3DMAX ainda não têm gerador FoxHat/SpiderWeb, mas o Build já cria as pastas vazias do pós-build em `Output/3D/` e `Output/3DMAX/`.

## Modos

| Modo | Menu Build | Layers | Saída |
|---|---:|---:|---|
| 3D | 5 | 1-150 | `Output/3D/` |
| 3DMAX | 6 | 1-200 | `Output/3DMAX/` |

## Árvore do pós-build

A mesma organização vale para `Output/3D/` e `Output/3DMAX/`:

```text
Output/3D/                         (ou Output/3DMAX/)
  squirrel                         executável Hamster
  worlds/
    <world>/
      <phase>/
        <scenario>/
          SpiderWeb.rs             dados e lógica gerados da fase/cenário
          SpiderWeb.bin            backend compilado da fase/cenário
  assets/
    meshes, bitmaps, modelos prontos e animações
  Filebox/
    <Category>/
      Class.sqlite
      <Subject>/
        Properties.sqlite
        Models/
        SRC/
        3D/
        Music/
  Libraries/
    FrontEnd/
      FrontEnd_Vulkan.txt
      FrontEnd_Wayland.txt
      shaders/
    BackEnd/
      TurtleBackend.bin
      HareBackend.bin
      LeopardSkate.bin             backend comum da FoxHat, quando existir
    conf/
      mode.conf
    data/
      models/                      legado atual; no 3D, assets/ assume esse papel
  Screen/
    0/
      FrontEnd/
        FrontEnd_Vulkan.txt
        FrontEnd_Wayland.txt
        shaders/
      BackEnd/
        AnubisStage.rs             backend da tela WolfStorm, quando houver UI
        AnubisStage.bin
```

## Onde o SpiderWeb fica

Antes do build, o SpiderWeb mora em:

```text
Creator/SpiderWeb/
  ConexãoSpiderWeb.rs
  Presets/
    Rust/3D/
    Vulkan/3D/
```

No pós-build 3D, o resultado dele fica junto da fase/cenário:

```text
Output/3D/worlds/<world>/<phase>/<scenario>/SpiderWeb.rs
Output/3D/worlds/<world>/<phase>/<scenario>/SpiderWeb.bin
```

No 3DMAX, a mesma regra dentro de `Output/3DMAX/worlds/...`.

Motivo: o SpiderWeb gera dados e lógica de cada fase. Então o artefato dele acompanha a fase/cenário em `worlds/`, em vez de ficar solto em `Libraries/BackEnd/`.

## Papel de cada pasta

- `worlds/`: o jogo como lugar. Mundo, dentro dele fases, dentro das fases cenários.
- `assets/`: matéria-prima para usar: meshes, bitmaps, modelos prontos e animações baixadas.
- `Filebox/`: subjects e objetos organizados por Category/Subject, com banco SQLite. O cenário referencia subjects; os arquivos pesados ficam no Filebox.
- `Libraries/FrontEnd/`: frontend comum que o Hamster lê.
- `Libraries/BackEnd/`: backends comuns do pacote, como Turtle, Hare e, quando existir, LeopardSkate.
- `Libraries/conf/`: configuração do modo, como `mode.conf`.
- `Screen/0/FrontEnd/`: frontend da tela inicial.
- `Screen/0/BackEnd/`: backend da tela inicial, como o AnubisStage da UI WolfStorm quando houver interface junto do 3D.

## Regra de cópia

Quem monta o pós-build é o Build.

- FoxHat escreve a cena/lógica.
- LynxLogic traduz a árvore.
- SpiderWeb gera `SpiderWeb.rs` da fase/cenário.
- Build compila para `SpiderWeb.bin` e copia para `worlds/<world>/<phase>/<scenario>/`.
- Build copia `assets/`, Filebox, frontends, shaders, backends comuns e configuração para o `Output` do modo.

## Estado atual

- Build opção **5) 3D**: cria as pastas vazias em `Output/3D/`; gerador ainda não existe.
- Build opção **6) 3DMAX**: cria as pastas vazias em `Output/3DMAX/`; gerador ainda não existe.
- `worlds/` e `assets/` já são criados vazios pelo Build.
- SpiderWeb ainda não está registrado no Build.
- Hoje o 2D copia modelos para `Output/2D/Libraries/data/models/`; nos modos 3D, `assets/` é a pasta planejada para esse papel.


## Referências do mundo e recursos futuros (2026-12-18)

O arquivo de fase/cenário do SpiderWeb deve guardar a composição do mundo — coordenadas, posicionamento, relações e referências — enquanto os objetos e recursos pesados continuam no Filebox. SpiderWeb poderá resolver e carregar os SVGs de animação indicados por essas referências; os SVGs não devem ser embutidos no .rs da fase.

A pasta assets/ é uma biblioteca de exemplos e recursos 3D para um futuro criador/organizador de mundos voltado a jogos e animes/vídeos. Ela contém matéria-prima reutilizável, não a descrição do mundo.

Câmera e fontes de luz (por exemplo, um objeto funcional chamado Sol) pertencem à composição/controle de renderização da cena. Não são sprites visíveis por padrão; podem ter propriedades e referências organizadas pelo Filebox.

A geração futura de quadros PNG em SVGs com layers nomeadas, incluindo uma layer de boca para sincronização labial, pertence ao pipeline OwnProgram/EagleHeart. É uma direção futura, não parte implementada do pós-build atual.
