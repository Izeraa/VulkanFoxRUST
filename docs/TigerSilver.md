# TigerSilver — tradutor de instruções 3D do Filebox

**Origem das instruções:** Filebox  
**Destinos gráficos:** Vulkan ou OpenGL  
**Código intermediário:** Rust (`.rs`)

## Responsabilidade

TigerSilver recebe instruções associadas aos objetos 3D organizados pelo Filebox e as traduz para instruções compatíveis com um destino gráfico: **Vulkan ou OpenGL**.

O tradutor gera um arquivo Rust (`.rs`) com o código/instruções necessários. Esse arquivo é compilado para produzir o binário.

## Fluxo conceitual

```text
Filebox -> instruções dos objetos 3D -> TigerSilver
        -> Vulkan ou OpenGL -> Rust (.rs) -> compilação -> binário
```

## Separação de responsabilidades

- **Filebox:** organiza categorias, classes, subjects e objetos; fornece a organização e as instruções associadas aos objetos 3D.
- **TigerSilver:** traduz as instruções dos objetos 3D para o destino gráfico Vulkan/OpenGL, usando Rust como código intermediário.
- **Hamster:** é o motor/runtime do VulkanFox e participa da execução e apresentação dos resultados, conforme as integrações implementadas.
- **SpiderWeb:** organiza cenários, mundos e fases; não deve ser confundido com o tradutor das instruções 3D do Filebox.

FoxSilver permanece como DSL de descrição/construção 3D. Esta definição enfatiza especificamente a tradução das instruções dos objetos 3D do Filebox; não se deve reduzir o trabalho do TigerSilver a simplesmente traduzir a sintaxe FoxSilver.

## Estado e limites

- **[definição arquitetural]** Entrada: instruções de objetos 3D do Filebox.
- **[definição arquitetural]** Destinos: Vulkan ou OpenGL.
- **[definição arquitetural]** Saída intermediária: arquivo Rust (`.rs`).
- **[definição arquitetural]** Resultado final: binário compilado a partir do Rust gerado.
- **[não presumir]** A definição não significa que o tradutor, os dois backends gráficos ou a compilação estejam concluídos.
- **[pendente de detalhamento]** Formato exato das instruções Filebox, ABI/forma de integração, seleção de backend e organização dos artefatos devem ser especificados antes de implementar.
