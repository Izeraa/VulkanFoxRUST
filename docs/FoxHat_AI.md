# FoxHat — Linguagem documentada e orientação para IAs

## Objetivo

FoxHat é a linguagem do ecossistema VulkanFox. Ela reúne lógica de programação geral e recursos especializados de criação 3D. Sua sintaxe e semântica devem ser explícitas e previsíveis, tanto para pessoas quanto para agentes de inteligência artificial.

A prioridade é definir e documentar a linguagem antes de ampliar sua implementação. Uma IA só consegue trabalhar com autonomia e produzir resultados grandes com consistência quando conhece os comandos disponíveis, seus parâmetros, seus efeitos e seus limites.

## Organização da família FoxHat

A classificação dos arquivos segue uma convenção simples de prefixos:

| Prefixo | Responsabilidade |
|---|---|
| `Script + nome` | Lógica geral da linguagem FoxHat. |
| `Script3D + nome` | Recursos específicos de 3D. |
| `RustScript + nome` | Lógica relacionada a Rust; também pertence à parte de lógica, não à parte 3D. |

Esses prefixos organizam responsabilidades dentro da família FoxHat. Eles não representam três linguagens independentes.

- **Script:** lógica geral, como funções, estruturas de controle, laços e programação orientada a objetos.
- **Script3D:** recursos específicos do contexto 3D, como elementos, atributos, movimentos, eventos, camadas, blocos e estruturas de cena.
- **RustScript:** recursos de lógica relacionados a Rust. Não deve ser classificado como 3D apenas por pertencer ao VulkanFox.

Ao criar ou reorganizar arquivos, preservar essa convenção. O nome do arquivo deve comunicar sua responsabilidade.

## Princípio central

**Primeiro definimos a linguagem; depois damos às IAs direção para construir com ela.**

A documentação não é um complemento opcional do FoxHat. Ela faz parte do contrato da linguagem e deve evoluir junto com seus comandos e com o parser.

## Contrato de cada comando

Cada comando documentado deve descrever, sempre que aplicável:

- **Nome:** identificador estável e explícito.
- **Finalidade:** o que o comando faz e qual problema resolve.
- **Sintaxe:** forma exata de escrita, incluindo blocos e encadeamentos permitidos.
- **Parâmetros:** nomes, tipos, unidades, valores aceitos e obrigatoriedade.
- **Contexto:** onde o comando pode aparecer e de quais elementos depende.
- **Efeito:** quais dados, propriedades ou elementos são alterados ou criados.
- **Resultado:** valor, elemento ou estado produzido, quando houver.
- **Erros e limites:** situações inválidas, restrições e comportamento esperado.
- **Exemplos:** usos mínimos e combinações reais.
- **Estado de implementação:** planejado, documentado, em desenvolvimento ou implementado.

Não se deve documentar como implementado um comando que exista apenas como proposta. A documentação deve distinguir claramente a especificação desejada do comportamento que o parser realmente suporta.

## Documentação como direção para IAs

A documentação do FoxHat deve permitir que uma IA:

1. descubra quais comandos existem;
2. entenda quando e por que utilizar cada comando;
3. conheça os parâmetros e combinações válidas;
4. componha comandos simples em estruturas maiores;
5. valide sua própria produção antes de solicitar execução;
6. reconheça recursos ainda não implementados e não os trate como disponíveis.

Exemplos devem ser consistentes com a gramática documentada. Quando houver mais de uma maneira de alcançar um resultado, a documentação deve explicar as diferenças e indicar a forma recomendada, sem esconder alternativas válidas.

## Separação entre linguagem, backend e ferramentas externas

FoxHat pertence ao VulkanFox. Sua sintaxe e sua semântica não devem depender da linguagem interna de uma ferramenta externa.

O backend do VulkanFox permanece em Rust. O parser, a validação, a representação interna das instruções e os tradutores são responsabilidades da infraestrutura do VulkanFox.

Quando uma ferramenta externa exigir outra linguagem, o VulkanFox poderá gerar essa linguagem como formato de saída. Por exemplo, um tradutor poderá gerar comandos Python para execução dentro do Blender. Isso não transforma Python na linguagem do backend nem exige que o VulkanFox seja implementado em Python.

O mesmo princípio permite trocar ou acrescentar destinos de tradução sem obrigar o usuário ou a IA a abandonar FoxHat.

## Fluxo conceitual

```text
Pessoa ou IA
    |
    v
FoxHat
    |
    v
Parser e validador em Rust
    |
    v
Representação interna das instruções
    |
    v
Tradutor ou executor adequado
    |
    +--> recursos nativos do VulkanFox
    |
    +--> integração com ferramentas externas, como Blender
```

Esse fluxo é uma direção arquitetural. Ele não afirma que todos os componentes ou tradutores já estejam implementados.

## Crescimento da linguagem

A linguagem deve crescer por comandos bem definidos, não por acúmulo de palavras sem semântica clara. Comandos simples devem poder ser combinados para formar operações complexas.

Antes de adicionar um comando, avaliar:

- se sua responsabilidade já é coberta por outro comando;
- se o nome comunica claramente sua finalidade;
- se seus parâmetros são coerentes com os demais comandos;
- se seu comportamento pode ser validado;
- se há exemplos suficientes para orientar pessoas e IAs.

Mudanças na sintaxe ou na semântica devem ser refletidas na documentação e, quando necessário, identificadas como mudanças incompatíveis.

## Regra de honestidade da especificação

FoxHat deve separar explicitamente:

- **Proposto:** ideia ainda em avaliação.
- **Especificado:** sintaxe e comportamento descritos, mas ainda não necessariamente implementados.
- **Implementado:** parser ou executor já oferece o comportamento documentado.
- **Validado:** comportamento verificado por testes ou exemplos executáveis.

Uma IA deve tratar recursos propostos ou apenas especificados como indisponíveis para execução, a menos que receba instrução explícita para trabalhar em sua implementação.

## Direção do projeto

O objetivo não é apenas criar uma linguagem para escrever cenas 3D. É construir uma interface expressiva e documentada que permita a pessoas e IAs dirigir o VulkanFox, combinando lógica geral e recursos 3D para produzir projetos e experiências complexas.

**O poder da IA aumenta quando ela recebe ferramentas claras, contratos confiáveis e uma direção bem definida.**
