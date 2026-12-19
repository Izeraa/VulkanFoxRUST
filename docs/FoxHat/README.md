# FoxHat

FoxHat é a linguagem declarativa do VulkanFox para descrever elementos, propriedades, operações e estruturas de criação 3D. Sua organização deve seguir o princípio já adotado no WolfStorm: separar responsabilidades em arquivos claros, especialmente **Structs** e **Blocks**.

A documentação e os arquivos da linguagem devem orientar tanto o parser em Rust quanto pessoas e agentes de IA que escrevem FoxHat.

## Organização conceitual

- **Structs:** definem os tipos de elementos e suas capacidades reconhecidas pela linguagem.
- **Blocks:** definem estruturas delimitadas por chaves, seu escopo, conteúdo permitido e regras de aninhamento.
- **Commands:** descrevem operações disponíveis sobre elementos.
- **Attributes:** descrevem propriedades e configurações dos elementos.
- **Events:** descrevem eventos e suas respostas, quando suportados pela linguagem.

Essa lista é uma divisão de responsabilidades proposta para a documentação. Não significa que todos esses arquivos ou recursos já estejam implementados.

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
