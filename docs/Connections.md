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

Quando aplicável, `ping() -> &'static str` responde `"pong"` para que o
Build possa verificar se o telefone está respondendo. Conexões também podem
expor operações reais, como `cargo_build_release`, `ensure_compiled`,
`reconhece`, `ler`, `traduzir` ou geração de código.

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

Os arquivos `.js` usados como entrada de DSL são arquivos de autoria e
seguem a sintaxe definida pelo projeto. Os arquivos
`Conexão+Nome.rs` são infraestrutura Rust usada para comunicação entre o
Build e os subsistemas.

Portanto:

- conexões permanecem em Rust;
- não criar versões `.js` das conexões;
- não tratar `Conexão.rs` como fonte da DSL;
- não mover para os arquivos de autoria as responsabilidades de localização,
  compilação ou comunicação entre pastas.
