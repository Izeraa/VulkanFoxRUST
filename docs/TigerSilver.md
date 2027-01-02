# TigerSilver — tradutor de instruções 3D do Filebox

**Origem das instruções:** Filebox  
**Destino gráfico principal:** Vulkan  
**Destino secundário possível:** OpenGL (compatibilidade)  
**Código intermediário:** Rust (`.rs`)

## Prioridade gráfica

TigerSilver faz parte de um projeto Vulkan-first. Seu desenho, desenvolvimento e testes devem priorizar Vulkan. OpenGL não é um destino equivalente: só deve ser considerado como alternativa secundária quando existir uma necessidade concreta de compatibilidade.

A existência dessa possibilidade não significa que OpenGL esteja implementado, nem que todo dispositivo sem Vulkan precise ser atendido por outro backend.

## Responsabilidade

TigerSilver recebe instruções associadas aos objetos 3D organizados pelo Filebox e as traduz para instruções compatíveis com o destino gráfico principal: **Vulkan**. Um destino OpenGL secundário pode ser avaliado separadamente, caso necessário.

O tradutor gera um arquivo Rust (`.rs`) com o código/instruções necessários. Esse arquivo é compilado para produzir o binário.

## Fluxo conceitual

```text
Filebox -> instruções dos objetos 3D -> TigerSilver
        -> Vulkan (principal) -> Rust (.rs) -> compilação -> binário
```

## Separação de responsabilidades

- **Filebox:** organiza categorias, classes, subjects e objetos; fornece a organização e as instruções associadas aos objetos 3D.
- **TigerSilver:** traduz as instruções dos objetos 3D para Vulkan prioritariamente, usando Rust como código intermediário.
- **Hamster:** é o motor/runtime do VulkanFox e participa da execução e apresentação dos resultados, conforme as integrações implementadas.
- **SpiderWeb:** organiza cenários, mundos e fases; não deve ser confundido com o tradutor das instruções 3D do Filebox.

FoxSilver permanece como DSL de descrição/construção 3D. Esta definição enfatiza especificamente a tradução das instruções dos objetos 3D do Filebox; não se deve reduzir o trabalho do TigerSilver a simplesmente traduzir a sintaxe FoxSilver.

## Estado e limites

- **[definição arquitetural]** Entrada: instruções de objetos 3D do Filebox.
- **[definição arquitetural]** Destino principal: Vulkan.
- **[possibilidade secundária]** OpenGL para compatibilidade, se houver necessidade concreta.
- **[definição arquitetural]** Saída intermediária: arquivo Rust (`.rs`).
- **[definição arquitetural]** Resultado final: binário compilado a partir do Rust gerado.
- **[não presumir]** A definição não significa que o tradutor, o backend Vulkan ou a compilação estejam concluídos.
- **[pendente de detalhamento]** Formato exato das instruções Filebox, ABI/forma de integração, seleção de backend e organização dos artefatos devem ser especificados antes de implementar.
