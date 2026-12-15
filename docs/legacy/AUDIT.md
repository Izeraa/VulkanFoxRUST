# Legacy audit — first reading

Leitura inicial dos arquivos enviados para `docs/legacy/` em 2026-12-15.
Isto não promove nada automaticamente para a documentação atual. É um mapa
para auditar com calma.

## Arquivos lidos

- `01 - Arquitetura.txt`
- `02 - Contexto para IA.txt`
- `03 - Guia de Código (Humanos).txt`
- `estrutura.txt`
- `estruturanewnn.txt`
- `FrontEnd_Vulkan_formato.txt`
- `Modulo_Toon.txt`
- `Arquivo de textoxaxsxaxs.txt` — gestos, toque, sensores e recomendações
- `asxsax` — rascunho DataRabbit
- `Pedidos.txt`
- arquivos pequenos de nomes, instalação e rascunhos sem valor de arquitetura

## Confirmado / aproveitável

- O caminho geral continua reconhecível: fonte DSL, tradução para
  `FrontEnd_Vulkan.txt` e `FrontEnd_Wayland.txt`, Build publicando
  `Output/2D`, Hamster lendo frontend e carregando backends.
- Pós-build antigo tem detalhes bons: frontends e shaders copiados para
  `Libraries/FrontEnd` e `Screen/0/FrontEnd`, backend por Screen em
  `Screen/0/BackEnd`, `Libraries/conf/mode.conf`, modelos em
  `Libraries/data/models` e executável `Output/2D/squirrel`.
- Backends dinâmicos com ABI C continuam sendo a ideia: Turtle, Hare e o
  backend de eventos da Screen.
- O formato do frontend continua útil: uma chave por linha, primeira chave
  repetida vale, chave desconhecida é ignorada, valor inválido vira aviso e
  a UI nunca para.
- Medidas em vw/vh/%/px/cm, regiões Head/Foot/sidebar/Body e fluxo de
  filhos continuam sendo base real do Hamster.
- A observação de que o parser aceita mais chaves do que o emissor genérico
  escreve continua importante para presets e tradução.

## Planejado / não implementado

- Módulo Toon e arquivo de cena próprio.
- Gestos completos de toque, multitouch, sensores e eventos ricos de
  celular além do que já existe em atributos e input.
- DataRabbit como banco/API completa; hoje a direção documentada é
  rusqlite planejado e DataRabbit como história.
- Backend pesado de elementos complexos além da tabela de ações; hoje isso
  é papel futuro do AnubisStage.
- FBX/.blend completos, skinning/animação/morph e câmera 3D em tempo real
  no nível descrito em alguns trechos antigos.
- FoxHat, LynxLogic, SpiderWeb, LeopardSkate e modos além do 2D.

## Falso / ultrapassado

- Entrada em `WolfStorm/Examples/*.rs` compilada com `rustc` e executada
  como gerador: não é o fluxo atual. Hoje a entrada é `prebuild/*.rs`
  contendo só WolfStorm/FoxHat, lida como texto DSL pelo Build.
- Autor escrevendo programa Rust, `main`, imports, flags ou estrutura de
  gerador: ultrapassado. Quem escreve só escreve a DSL.
- Código e nomes em português como regra: ultrapassado. Código e comandos
  são em inglês; português fica em cabeçalhos e documentação.
- BatGalaxy como backend atual: ultrapassado. O backend atual é
  AnubisStage; BatGalaxy é história.
- `Libraries/conf/conf.txt` como configuração atual: conferir antes de
  usar; o Build atual escreve `mode.conf`.
- Menu antigo com 2D na opção 1: ultrapassado. Hoje 1 é 2DMAX
  placeholder e 2 é 2D.
- `Output/2DA` como nome oficial: falso; o Build publica `Output/2D`.
- Afirmações de FBX/.blend, texturas, skinning e animação funcionando sem
  ressalva devem ser tratadas como não confirmadas até teste no código.

## Próxima auditoria

1. Extrair do pós-build antigo só o que ainda bate com `Build.rs` e
   HamsterPaths.
2. Comparar `FrontEnd_Vulkan_formato.txt` com HamsterParse atual e com o
   `adaptation=` novo do DogRock.
3. Separar gestos/sensores em plano de atributos/eventos, sem fingir que o
   input já reconhece tudo.
4. Decidir o que do Toon vira plano futuro e o que fica só história.
