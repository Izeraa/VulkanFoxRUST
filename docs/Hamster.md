# Hamster

Hamster is the VulkanFox runtime. It does not read WolfStorm source. It
reads the frontend files DogRock generated, lays out the interface, handles
input, rasterizes/renders, presents through Wayland + Vulkan, and loads
backends such as Turtle, Hare and AnubisStage.

## Main modules

| Module | Role |
|---|---|
| `HamsterParse` | Reads `FrontEnd_Vulkan.txt`; invalid lines become warnings, the UI never stops. |
| `HamsterTypes` | Shared `Element`, `UiState`, tags, measures, dock info and adaptation properties. |
| `HamsterLayout` | Computes pixel rectangles from vw/vh/%/px/cm on every resize; regions, flow, mobile mode and adaptation behavior. |
| `HamsterInput` | Clicks, keys, focus, dropdown/sidebar toggles, screen actions and adapted element toggles. |
| `HamsterRender` | Draw order, visibility, hit-test and vertices without Vulkan objects. |
| `HamsterRaster` | CPU rasterization copied to the swapchain. |
| `HamsterWindow` | Wayland window, event loop, backend startup and Vulkan present. |
| `HamsterLayers` | 210 semantic layers and runtime layer commands. |
| `HamsterBackendRuntime` | Loads Turtle, Hare and AnubisStage backends per Screen. |
| `HamsterAssets` / `HamsterGltf` | glTF/GLB scenes for viewport/body3d; FBX and .blend are still planned. |

## Frontend contract

Each element section may contain `tag`, `id`, `parent_index`, measures,
colors, events, dock fields and adaptation fields:

```text
[ELEMENT_1]
parent_index=0
tag=sidebarleft
id=menu
width=18.00vw
adaptation=LeftSideAdaptation
adaptation_priority=10
```

Unknown keys are ignored so the format can grow. Repeated keys keep the
first value. Parent indexes must point to an earlier element.

## Adaptation behavior

DogRock emits adaptation presets; Hamster applies them.

- `LeftAdaptation` / `RightAdaptation`: desktop sidebar; mobile side panel that opens and closes over the content.
- `LeftSideAdaptation` / `RightSideAdaptation`: mobile mini sidebar, about 48–72px wide.
- `UpAdaptation`, `FootAdaptation`, `MainAdaptation`: top, bottom and center regions.
- `StackAdaptation`: children in a row pile vertically on mobile.
- `OverflowAdaptation`: excess children leave the flow instead of squeezing the others.
- `BalloonAdaptation`: floating overlay; on mobile it can grow into a larger panel.
- `PanelAdaptation`: system-menu style overlay layer.
- `Dropdown*Adaptation`: direction is preserved for dropdown behavior.
- `HoverAdaptation`: touch opens/closes what hover would show on desktop.
- `SafeAreaAdaptation`: keeps a safe margin from mobile screen edges.
- `KeyboardAdaptation`: focused element rises above the virtual keyboard area.
- `CollapseAdaptation`: collapsed state reduces the element to a header height.
- `OrientationAdaptation` and `PriorityAdaptation` are carried in the element data for layout decisions and future refinement.

## Limits today

- 2D is rasterized on CPU before Vulkan present; the GPU 2D pipeline is not connected yet.
- Complex-element backend behavior is still mostly the AnubisStage action table, not full stateful element intelligence.
- Priority ordering inside overflow and orientation-specific layouts are intentionally simple in this first adaptation pass.
- FBX and .blend import are planned, not implemented.

## Tests

Run the Hamster library tests with Cargo from `Hamster/`. The adaptation
layout test proves that a `LeftSideAdaptation` sidebar becomes mini on
mobile and `StackAdaptation` piles row children vertically.
## Celular em retrato

Altura maior que largura ativa o modo celular no layout automático. Elementos com propriedade de adaptação, e seus filhos, têm texto ajustado à largura disponível; filhos de `LeftSideAdaptation`/`RightSideAdaptation` ficam dentro da mini sidebar e o conteúdo principal não desliza para baixo dela.

## Botões 📱 e 💻

Na barra da janela `xdg_toplevel`, o botão 📱 força o modo celular/responsividade e o botão 💻 força o modo computador normal. O modo ativo fica destacado. Sem apertar nenhum, o automático continua valendo: altura maior que largura entra em modo celular.
