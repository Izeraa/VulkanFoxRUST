# FoxHat

FoxHat é a linguagem do VulkanFox. Ela reúne lógica de programação geral e recursos especializados de criação 3D. A separação entre essas responsabilidades é identificada diretamente pelo prefixo dos arquivos.

A documentação e os arquivos da linguagem devem orientar tanto o parser em Rust quanto pessoas e agentes de IA que escrevem FoxHat.

## Organização da família FoxHat

A família utiliza três prefixos:

| Prefixo | Responsabilidade |
|---|---|
| `Script + nome` | Lógica geral da linguagem FoxHat. |
| `Script3D + nome` | Recursos específicos de 3D. |
| `RustScript + nome` | Lógica relacionada a Rust, também pertencente à parte de lógica, não à parte 3D. |

Essa convenção é a regra de classificação dos arquivos da família. O prefixo indica a responsabilidade do arquivo; não significa que cada grupo seja uma linguagem independente.

### Script

Arquivos iniciados por `Script` descrevem recursos de lógica geral, como funções, estruturas de controle, laços e programação orientada a objetos.

### Script3D

Arquivos iniciados por `Script3D` descrevem recursos próprios do contexto 3D, como elementos, atributos, movimentos, eventos, camadas, blocos e estruturas de cena.

### RustScript

Arquivos iniciados por `RustScript` também pertencem à lógica geral. Eles representam uma parte da lógica relacionada a Rust e não devem ser classificados como recursos 3D apenas por fazerem parte do VulkanFox.

## Organização conceitual

Independentemente do prefixo, a documentação pode separar responsabilidades como:

- **Structs:** definem tipos e estruturas reconhecidas pela linguagem.
- **Blocks:** definem estruturas delimitadas por chaves, seu escopo, conteúdo permitido e regras de aninhamento.
- **Commands:** descrevem operações disponíveis.
- **Attributes:** descrevem propriedades e configurações.
- **Events:** descrevem eventos e suas respostas.

Essa lista organiza responsabilidades; não significa que todos os recursos já estejam implementados.

## Relação entre Structs e Blocks

Structs definem **o que existe e quais capacidades possui**. Blocks definem **como organizar declarações e instruções em um contexto**.

Um bloco pode declarar ou configurar elementos definidos por structs, desde que essa relação esteja prevista na especificação. A existência de um struct não cria automaticamente um bloco com o mesmo nome.

## Contrato documental

Cada definição deve informar:

- nome e finalidade;
- sintaxe reconhecida;
- parâmetros e tipos;
- contexto e conteúdo permitido;
- efeitos e resultados;
- restrições e erros;
- exemplos;
- estado: proposto, especificado, implementado ou validado.

## Regra de implementação

A documentação deve refletir o comportamento real do parser. Recursos planejados não podem ser apresentados como se já fossem executáveis. A gramática deve ser definida antes de ampliar o parser e os tradutores.

## Arquivos relacionados

- [Structs](Structs.md)
- [Blocks](Blocks.md)
