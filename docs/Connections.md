# Central telefônica e conexões

## Modelo

O `Build.rs` é a **central telefônica** do VulkanFox. Ele fica na raiz,
conhece o mapa dos subsistemas, registra os telefones disponíveis e coordena
as chamadas necessárias para construir, preparar e executar o projeto.

Cada pasta ou subsistema possui, quando necessário, seu próprio
`Conexão+Nome.rs`. Esse arquivo é o **telefone da pasta**: uma interface Rust
pela qual o Build conversa com aquele subsistema.

A conexão é responsável pelos detalhes concretos que pertencem à sua pasta,
por exemplo:

- caminhos internos de arquivos e diretórios;
- localização do `Cargo.toml` e das fontes;
- comandos específicos que precisam ser executados;
- arquivos e artefatos que o subsistema recebe ou entrega;
- operações que só aquele subsistema sabe realizar.

O Build não precisa conhecer todos esses detalhes. Ele chama as funções
expostas pelo telefone e coordena a sequência geral.

## Regra de dependência

```text
                 Build.rs
             central telefônica
               /     |     \
              /      |      \
     ConexãoWolfStorm.rs  ConexãoDogRock.rs  ConexãoHamster.rs
          telefone           telefone          telefone
             |                  |                 |
        pasta WolfStorm     pasta DogRock     pasta Hamster
```

- **Build.rs conhece as conexões** e decide quando chamar cada uma.
- **Cada conexão conhece sua própria pasta** e guarda os caminhos concretos
  e os procedimentos internos daquele subsistema.
- **Uma pasta não precisa conhecer o endereço físico de outra pasta.**
- **Conexões não chamam outras conexões diretamente.** Quando dois subsistemas
  precisam trocar informações, o Build recebe o resultado de um e o entrega
  ao outro.
- A conexão não é outro Build: ela atende às chamadas da central e responde
  com resultados, erros ou artefatos.

Isso evita caminhos relativos frágeis espalhados pelo projeto, como
`../../Creator/DogRock/...`, e reduz o acoplamento entre pastas.

## Três responsabilidades: comunicação, execução e entrega

Toda conexão participa da arquitetura por uma interface de comunicação, mas
isso **não significa que todas devam trabalhar da mesma maneira**. É importante
separar três responsabilidades:

1. **Comunicação — como o telefone conversa com a central.**
   Define as funções públicas que o Build pode chamar, os parâmetros aceitos
   e a maneira de informar sucesso, falha ou resultados.
2. **Execução — o ofício próprio daquela pasta.**
   É o trabalho interno: executar Cargo ou Rustc, ler uma DSL, analisar
   arquivos, traduzir uma árvore, compilar shaders, baixar dependências,
   gerar código ou preparar diretórios.
3. **Entrega — o que volta para a central.**
   Pode ser uma informação, uma estrutura tipada, uma lista de caminhos,
   conteúdo gerado, um artefato compilado ou apenas a confirmação de uma ação.

A central precisa entender como pedir um trabalho e como receber sua resposta.
Ela não precisa assumir o trabalho interno do telefone.

### Cada telefone tem seu próprio ofício

Exemplos de interfaces válidas:

| Conexão | Comunicação / operação exposta | Execução interna | Entrega |
|---|---|---|---|
| WolfStorm | `reconhece()`, `ler()` | Reconhece e analisa a DSL | Árvore neutra e avisos |
| DogRock | `traduzir()` | Traduz elementos visuais para destinos Vulkan/OpenGL e gera as saídas Rust ou 2D existentes | Instruções gráficas e artefatos de frontend |
| Hamster | `cargo_build_release()` | Executa o build do crate | Resultado do build ou erro |
| GLSL | `ensure_compiled()` | Verifica e compila shaders | Caminhos dos artefatos SPIR-V |
| TigerGold | função de tradução/geração | Traduz entrada JavaScript ou C para Rust e compila o resultado | Código Rust gerado e binário |
| TigerSilver | função de tradução/geração 3D | Traduz instruções Filebox 3D para Vulkan/OpenGL por meio de Rust | Código Rust gerado e binário |

Esses nomes são exemplos de operações específicas, não uma lista de funções
obrigatórias para todas as conexões.

### Não criar um protocolo operacional artificial

A unidade da arquitetura é a **interface com a central**, não a uniformidade
do trabalho interno.

- Uma conexão que compila um crate pode oferecer `cargo_build_release()`.
- Uma conexão que lê arquivos pode oferecer `ler()` ou `reconhece()`.
- Um tradutor pode oferecer `traduzir()`.
- Uma conexão de shaders pode oferecer `ensure_compiled()`.
- Uma conexão que baixa ou prepara dependências pode oferecer uma operação
  própria de preparação e entrega.
- Uma conexão que apenas fornece informações não precisa fingir que compila
  alguma coisa.

Não obrigar todas as conexões a implementar `cargo_build_release()`,
`ping()`, ou qualquer outra função que não faça sentido para elas.
`ping()` pode ser útil para diagnóstico, mas é opcional e só deve existir
quando a conexão participar desse mecanismo.

Também não exigir que todas retornem o mesmo tipo de dado. Cada operação deve
devolver o resultado mais claro e útil para o seu ofício. Quando houver falha,
deve comunicá-la de forma explícita, sem esconder erros como se fossem sucesso.

**Regra de ouro: a central coordena; cada telefone conhece seu próprio ofício.**

## Onde ajustar quando algo muda

O registro das conexões fica no início de `Build.rs`, por meio de declarações
`#[path = "..."]`. Se uma pasta ou o próprio arquivo de conexão mudar de
local, é ali que a central atualiza o endereço do telefone.

Os caminhos internos do subsistema — por exemplo, seu manifest, fontes,
diretórios de entrada e saída — devem ficar no respectivo
`Conexão+Nome.rs`. Assim, o Build não precisa ser reescrito sempre que um
detalhe interno daquela pasta mudar.

Em resumo: **o Build conhece onde está cada telefone; o telefone conhece os
detalhes da própria pasta.**

## Contrato de uma conexão

Uma conexão pode expor constantes como:

- `NOME`: nome do subsistema;
- `PASTA`: diretório do subsistema, relativo à raiz do projeto;
- `PAPEL`: responsabilidade arquitetural;
- `ESTADO`: estágio de implementação;
- `MANIFEST`, `FONTES`, `SAIDA`: caminhos pertencentes ao subsistema;
- `RECEBE_DE`, `ENTREGA_PARA`: relações de fluxo de informação;
- `OFERECE`, `PRODUZ`: recursos e artefatos disponibilizados.

Nem toda conexão precisa declarar todos esses itens. Ela deve expor somente
o que faz sentido para sua responsabilidade.

Uma conexão pode oferecer uma ou várias operações específicas. Os parâmetros
e retornos devem representar o trabalho real daquela operação. Prefira tipos
Rust explícitos e resultados que permitam à central decidir o próximo passo,
sem obrigá-la a conhecer os detalhes internos da execução.

## Fluxo de comunicação

Exemplo do fluxo WolfStorm:

1. O Build recebe o arquivo de autoria e chama a conexão WolfStorm.
2. WolfStorm reconhece e lê a sintaxe, devolvendo uma estrutura neutra.
3. O Build entrega essa estrutura à conexão DogRock.
4. DogRock traduz e devolve os arquivos de frontend.
5. O Build coordena as próximas etapas e entrega os artefatos à Hamster
   quando necessário.

WolfStorm não precisa importar DogRock, e DogRock não precisa importar
Hamster. A central faz a ligação entre eles.

## Separação entre autoria e infraestrutura

Os arquivos `.rs` de autoria contêm exclusivamente a sintaxe da DSL
(WolfStorm ou FoxHat). Eles são lidos como texto pelo Build e interpretados
pelo parser Rust correspondente; não são compilados diretamente como crates
Rust e não precisam declarar `main()`.

Os arquivos `Conexão+Nome.rs` são infraestrutura Rust usada para comunicação
entre o Build e os subsistemas. Embora compartilhem a extensão, têm funções
e gramáticas diferentes.

Portanto:

- a autoria das DSLs usa arquivos `.rs` com sintaxe própria;
- conexões e parsers são implementados em Rust convencional;
- o Build distingue arquivos de autoria de módulos de infraestrutura pelo
  caminho e pela função, não apenas pela extensão;
- não misturar código de conexão ou compilação dentro dos arquivos de autoria.
