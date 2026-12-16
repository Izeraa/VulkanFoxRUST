# RequireKeyboard — requisito de entrada por teclado

**Estado: [PLAN] — decisão de documentação; ainda não implementado no parser, no DogRock ou no Hamster.**

## Objetivo

`RequireKeyboard` declara que um elemento precisa aceitar entrada por teclado. A propriedade descreve uma **necessidade de interação**, não o tipo de dispositivo nem o sistema operacional.

O nome foi escolhido para expressar o requisito do elemento sem obrigar o autor a escrever regras separadas para celular, tablet e desktop.

## Princípio: detectar capacidades, não adivinhar dispositivos

A engine não deve concluir que existe um teclado físico apenas porque está em um PC, nem que não existe porque está em um celular.

Exemplos:

- Um desktop normalmente usa teclado físico.
- Um celular normalmente solicita o teclado virtual ao focar um campo de texto.
- Um tablet pode usar teclado virtual ou um teclado físico conectado.
- Um celular conectado a teclado Bluetooth deve poder usar esse teclado físico.
- Um desktop sem teclado disponível não deve ser tratado como se a capacidade estivesse presente.

A decisão deve considerar os dispositivos de entrada realmente disponíveis no runtime. O sistema operacional pode influenciar como a capacidade é consultada e como o teclado virtual é solicitado, mas não deve ser a classificação principal.

## Sintaxe proposta

A propriedade pertence conceitualmente ao grupo de atributos de entrada, separado das propriedades visuais e de layout:

```text
TextField campo_busca() {
    core.inputatt {
        .requirekeyboard = true
    }
}
```

Esta sintaxe é uma proposta para a DSL. O grupo `inputatt` e o campo `requirekeyboard` ainda precisam ser adicionados ao modelo tipado e ao parser antes de serem considerados utilizáveis.

## Comportamento esperado

Quando `RequireKeyboard` estiver ativo:

1. O elemento declara que precisa receber entrada por teclado.
2. O Hamster consulta as capacidades de entrada disponíveis no ambiente.
3. Se houver teclado físico, a entrada é encaminhada normalmente ao elemento focado.
4. Se não houver teclado físico e o ambiente oferecer um método de entrada virtual, o runtime solicita esse método quando o elemento apropriado receber foco.
5. A solicitação do teclado virtual não deve acontecer automaticamente ao abrir a aplicação; deve ocorrer em resposta ao foco/interação com o campo.
6. Se não houver nenhum método de entrada disponível, o runtime deve sinalizar a indisponibilidade de forma controlada, sem fingir que a entrada foi atendida.

A propriedade não escolhe Android, Linux ou Windows. Cada backend pode usar a API nativa apropriada para consultar dispositivos e solicitar um método de entrada virtual.

## Relação com KeyboardAdaptation

As duas propriedades têm responsabilidades diferentes e podem ser usadas juntas:

- `RequireKeyboard`: declara que o elemento precisa aceitar entrada por teclado e permite ao runtime escolher entre teclado físico e método de entrada virtual.
- `KeyboardAdaptation`: adapta a posição ou o tamanho do elemento quando o teclado virtual ocupa parte da tela, evitando que o campo focado fique escondido.

Exemplo conceitual:

```text
TextField campo_usuario() {
    core.inputatt { .requirekeyboard = true }
    core.adaptatt { .adaptation = "KeyboardAdaptation" }
}
```

Não se deve usar `KeyboardAdaptation` como substituto de `RequireKeyboard`: uma trata do espaço ocupado pelo teclado virtual; a outra declara a necessidade de entrada.

## Elementos que podem receber a propriedade

O preset inicial deve considerar campos e controles que realmente precisam de entrada textual, por exemplo:

- `TextField`
- `TextArea`
- `SearchField`
- `CommandInput`

A propriedade não deve ser aplicada indiscriminadamente a todos os elementos da interface. Botões, imagens, ícones e textos estáticos não precisam dela.

## Responsabilidades por camada

| Camada | Responsabilidade planejada |
|---|---|
| WolfStorm | Permitir declarar `core.inputatt.requirekeyboard` |
| Parser Rust | Preservar o valor tipado no elemento |
| DogRock | Traduzir o requisito para a representação de frontend |
| Hamster | Consultar capacidades de entrada, encaminhar teclado físico e solicitar método virtual quando necessário |
| Backend de plataforma | Integrar as APIs nativas de entrada do sistema |

## Regras importantes

- Não amarrar a propriedade a nomes de sistemas operacionais ou categorias fixas de dispositivos.
- Não presumir que todo PC tem teclado físico ou que todo celular não tem.
- Não abrir teclado virtual sem foco ou intenção de entrada.
- Não confundir disponibilidade de teclado com adaptação de layout.
- Preservar o funcionamento com teclado físico quando um teclado virtual também estiver disponível.
- A ausência de teclado deve ser tratada como uma condição de runtime, não como erro de sintaxe da DSL.

## Próximas etapas de implementação

1. Definir o tipo e o campo `requirekeyboard` em `WolfStormAttributes2D.rs`.
2. Atualizar o parser para ler `core.inputatt` sem achatar a árvore tipada.
3. Fazer DogRock preservar o requisito na saída de frontend.
4. Definir no Hamster uma abstração de capacidades de entrada e solicitação de método de entrada virtual.
5. Implementar e testar primeiro o caminho Linux/Wayland; depois adicionar os backends de outras plataformas.
6. Testar teclado físico, teclado virtual, teclado Bluetooth e ausência de método de entrada.

Até que essas etapas sejam implementadas e testadas, `RequireKeyboard` é apenas uma especificação planejada e não deve ser anunciada como funcional.
