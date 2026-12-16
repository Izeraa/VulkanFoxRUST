# 2D e 2D MAX

O 2D MAX é praticamente igual ao 2D em tudo. A diferença está no que a build monta no final.

## 2D

O modo 2D recebe dois arquivos `.txt`.

Isso é bom e leve: a interface é descrita nesses dois arquivos de texto e o restante do sistema lê e usa essa descrição.

## 2D MAX

O modo 2D MAX não montará os dois arquivos `.txt`.

Em vez disso, ele montará um resultado Rust traduzido e compilado para binário.

Nesse resultado, os elementos poderão carregar não apenas sua descrição visual, mas também contratos de responsabilidade e comportamento. A proposta é que o resultado deixe de ser somente uma lista de coisas para desenhar e passe a representar elementos com identidade, propriedades e capacidades definidas.

O 2D MAX ainda não está implementado. As definições abaixo registram a direção arquitetural proposta, não funcionalidades existentes.

## Elementos com identidade e comportamento

Um elemento WolfStorm representa uma intenção semântica. Por exemplo, `Button` não deve ser entendido apenas como um retângulo com texto: é um botão, com responsabilidades próprias.

No 2D MAX, essa identidade poderá ser preservada no resultado compilado. O elemento poderá declarar ou receber um conjunto padronizado de capacidades, por exemplo:

- **Identidade e estrutura:** tipo do elemento, id, relação pai/filho e propriedades.
- **Apresentação:** conteúdo, estilo, dimensões e regras de layout.
- **Interação:** ativação, foco, seleção, entrada por toque ou teclado e resposta a eventos.
- **Estado:** estados necessários ao funcionamento do elemento, como pressionado, selecionado, aberto, fechado ou desabilitado.
- **Acessibilidade e semântica:** papel do elemento e informações necessárias para tecnologias assistivas, quando aplicável.
- **Adaptação:** regras para mudar de apresentação ou interação conforme o ambiente.

Essas capacidades são exemplos de categorias para o contrato dos elementos, não uma lista de campos já definida. Nem todo elemento precisa de todas elas. Um `Text`, por exemplo, não precisa ter o mesmo contrato de interação de um `Button`; um `DataGrid` pode exigir estado e comportamento mais complexos.

### Responsabilidade não significa duplicar código em cada elemento

A proposta não é transformar cada elemento em um programa independente nem copiar a implementação de comportamentos comuns para todos eles.

O sistema deverá oferecer contratos e comportamentos padronizados que os elementos possam combinar ou especializar. Assim, elementos diferentes podem compartilhar foco, ativação, navegação, seleção ou outras capacidades sem duplicar suas implementações.

Elementos simples podem usar comportamentos comuns. Elementos complexos podem exigir estado próprio, lógica especializada ou suporte de backend.

## Separação entre elemento, comportamento e backend

A arquitetura proposta separa três perguntas:

1. **Elemento — o que sou?** Define a identidade semântica, as propriedades e as responsabilidades da peça.
2. **Comportamento — como devo agir?** Define regras, estados, interações e respostas a eventos.
3. **Backend — como isso será executado?** Converte as operações necessárias para os recursos concretos da plataforma gráfica escolhida.

Essa separação permite que a identidade de um elemento não fique presa à API usada para desenhá-lo. Um botão continua sendo um botão, independentemente de o backend usar Vulkan ou OpenGL.

O DogRock continua responsável pela tradução da linguagem e pela preparação da representação de saída. O Hamster continua sendo o runtime que recebe e executa o resultado. A definição exata de quais responsabilidades ficam no código compilado e quais permanecem no runtime deverá ser estabelecida durante a implementação.

## Instruções neutras e escolha do backend gráfico

O resultado do 2D MAX deverá evitar acoplar suas instruções semânticas diretamente a Vulkan ou OpenGL.

A proposta é usar uma representação intermediária com operações e recursos definidos pelo próprio VulkanFox. Essa representação descreve **o que precisa acontecer**, sem exigir que o arquivo de instruções determine diretamente **como a GPU fará isso**.

O Hamster poderá selecionar ou inicializar um backend compatível, considerando:

- APIs disponíveis no sistema;
- recursos e capacidades da GPU e do driver;
- versão e extensões necessárias;
- recursos exigidos pelo programa;
- limitações e alternativas de cada backend.

Vulkan e OpenGL são possibilidades de backend. A escolha não deve ser presumida como automática ou sempre possível: a compatibilidade precisa ser verificada. Se uma instrução exigir um recurso sem equivalente no backend selecionado, o sistema deverá rejeitar essa combinação, usar uma alternativa válida quando houver ou informar claramente a limitação.

### Contrato de portabilidade

Para que a representação seja realmente neutra:

- as instruções devem ter significado definido pelo VulkanFox, não significado implícito de uma API específica;
- recursos, estados, formatos e operações precisam de regras documentadas;
- capacidades necessárias devem poder ser identificadas antes da execução;
- cada backend deve declarar quais capacidades suporta;
- diferenças que não possam ser abstraídas devem permanecer explícitas;
- o formato precisa de identificação e versão para permitir evolução e validação.

Nem todo recurso específico de Vulkan possui equivalência direta em OpenGL. Portanto, neutralidade não significa prometer que qualquer programa funcionará em qualquer backend. Significa permitir compatibilidade verificável e alternativas explícitas.

## O que o arquivo binário representa

O `.bin` é o artefato de saída, não uma garantia automática de portabilidade.

A proposta ainda precisa decidir sua composição interna: quais partes serão dados/instruções estruturadas, quais partes serão código compilado e como os contratos dos elementos serão representados. Não se deve confundir o arquivo-fonte DSL `.rs` com esse artefato final.

O arquivo `.rs` escrito pelo autor continua contendo a sintaxe WolfStorm desde o início. Ele é lido como texto DSL pelo Build e pelo tradutor; não é compilado diretamente como um programa Rust convencional e não precisa de `main()`.

## Papel do tradutor e do Build

O tradutor continua gerando os arquivos `.txt` para o modo 2D e também prepara a saída Rust do 2D MAX. Existem pastas destinadas a isso.

Quem copia e monta o resultado final é o Build.

Ou seja: o tradutor traduz e gera os arquivos nas pastas dele; o Build é quem copia e monta o resultado final de cada modo. O tradutor não deve ser limitado por causa dos modos: ele continua montando várias coisas, e o Build seleciona as saídas corretas.

No DogRock, essas pastas são:

- `Creator/DogRock/Generators/TXT/` para os arquivos `.txt` do 2D;
- `Creator/DogRock/Generators/RS/` para a saída Rust do 2D MAX.

## Relação com os elementos WolfStorm

Os elementos já formam o vocabulário semântico da interface. O 2D MAX deve aproveitar essa identidade, em vez de reduzir todos os elementos a formas visuais genéricas.

A separação entre elemento e propriedade de responsividade continua válida:

- **Elemento:** a peça declarada, como `Button`, `Sidebar`, `Table` ou `NavigationDrawer`.
- **Comportamento:** as capacidades e regras que determinam como a peça responde.
- **Propriedade de adaptação:** indica como a peça muda entre contextos, como desktop e celular.
- **Backend:** executa as operações necessárias usando a API gráfica disponível.

Uma propriedade de adaptação não se torna automaticamente um elemento ou um backend. Ela continua sendo uma regra aplicada ao elemento.

## Estado atual

O 2D MAX ainda não está implementado.

No menu do Build, ele é a opção `1) 2DMAX`, apenas como placeholder. O 2D continua sendo a opção `2) 2D`.

O DogRock ainda não gera a saída Rust do 2D MAX. As pastas `Generators/TXT/` e `Generators/RS/` estão declaradas, mas ainda não são o caminho real de saída. O Build ainda precisa copiar os resultados de acordo com o modo.

## Etapas arquiteturais propostas

A implementação deverá avançar sem misturar decisões ainda abertas com funcionalidades existentes:

1. Definir a representação intermediária neutra e seu contrato/versionamento.
2. Definir como a identidade, as propriedades e os comportamentos dos elementos serão preservados nessa representação.
3. Definir o modelo de capacidades e a negociação entre Hamster e backends.
4. Definir a fronteira entre instruções estruturadas, código compilado e responsabilidades do runtime.
5. Implementar um primeiro caminho mínimo com um conjunto pequeno de elementos e comportamentos.
6. Validar a mesma saída em mais de um backend quando houver suporte real, registrando diferenças e limitações.
7. Integrar a geração e a cópia dos artefatos ao DogRock e ao Build sem alterar o fluxo funcional do modo 2D.

Essas etapas são propostas de trabalho. Não indicam que o formato binário, a negociação de backend ou os comportamentos compilados já existam.
