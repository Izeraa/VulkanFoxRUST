# TigerGold — tradutor de linguagens para Rust

**Nome atual:** TigerGold  
**Nome anterior:** AnubisStage  
**Nome histórico anterior:** BatGalaxy

## Responsabilidade atual

TigerGold recebe código escrito em **JavaScript ou C** e o traduz para **Rust**. O resultado intermediário é um arquivo-fonte Rust (`.rs`), que depois é compilado para produzir o binário correspondente.

```text
JavaScript ou C -> TigerGold -> Rust (.rs) -> compilação -> binário
```

JavaScript e C são alternativas de linguagem de entrada. A saída definida é Rust; não se trata de executar JavaScript diretamente no runtime.

## Separação do fluxo DSL

TigerGold não altera a regra de autoria das DSLs WolfStorm e FoxHat:

- arquivos de entrada WolfStorm/FoxHat continuam sendo `.rs` desde o início e contêm sintaxe DSL lida como texto;
- esses arquivos DSL não são programas Rust convencionais e não são compilados diretamente;
- a entrada JavaScript ou C pertence ao fluxo próprio do TigerGold;
- o `.rs` produzido pelo TigerGold é código Rust gerado, destinado à compilação.

Existem, portanto, dois usos distintos da extensão `.rs`: arquivo de autoria contendo DSL e arquivo Rust intermediário gerado. Não confundir suas funções.

## Histórico de nomes

Os nomes abaixo representam momentos diferentes do mesmo componente histórico, não três tradutores independentes:

1. **BatGalaxy** — nome mais antigo.
2. **AnubisStage** — nome intermediário.
3. **TigerGold** — nome atual.

Referências antigas a AnubisStage podem continuar presentes em diretórios, arquivos, símbolos e artefatos. A atualização do nome arquitetural não comprova uma migração física desses identificadores.

## Relação com os demais tradutores

- **DogRock:** traduz elementos visuais para instruções Vulkan/OpenGL e pode gerar Rust para compilação em binário.
- **TigerGold:** traduz código JavaScript ou C para Rust e compila o resultado em binário.
- **TigerSilver:** traduz instruções de objetos 3D do Filebox para instruções Vulkan/OpenGL, usando Rust como código intermediário compilável.

## Estado e limites

- **[definição arquitetural]** Entrada JavaScript ou C.
- **[definição arquitetural]** Saída Rust (`.rs`).
- **[definição arquitetural]** Compilação do Rust gerado para binário.
- **[não presumir]** A definição da responsabilidade não significa que todos os parsers, tradutores, recursos de compatibilidade ou etapas de compilação já estejam implementados.
- **[não presumir]** Não renomear diretórios, arquivos ou símbolos antigos sem verificar suas referências no Build e nos demais componentes.
