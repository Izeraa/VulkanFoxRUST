# TigerGold — backend de elementos WolfStorm

**Nome atual:** TigerGold  
**Nome anterior:** AnubisStage  
**Nome histórico anterior:** BatGalaxy  
**Família:** WolfStorm (interface 2D)

## Identidade e histórico de nomes

TigerGold e AnubisStage não são dois componentes diferentes. São nomes usados em momentos diferentes para o mesmo componente da arquitetura WolfStorm.

A sequência de nomes documentada é:

1. **BatGalaxy** — nome da implementação/backend antigo.
2. **AnubisStage** — nome adotado posteriormente para o backend que substituiu BatGalaxy.
3. **TigerGold** — nome atual do componente, anteriormente chamado AnubisStage.

Portanto, quando a documentação ou o código legado mencionar AnubisStage, isso deve ser interpretado como uma referência ao componente atualmente denominado TigerGold, salvo quando o contexto estiver tratando explicitamente do histórico de nomes.

O nome TigerGold é o nome arquitetural atual. A presença de diretórios, arquivos, artefatos compilados ou identificadores internos com o nome AnubisStage não significa que exista um segundo backend independente. Esses caminhos podem permanecer com o nome antigo até uma migração específica ser planejada e realizada.

## Responsabilidade

TigerGold é o backend da família WolfStorm responsável por apoiar os elementos complexos da interface, especialmente quando eles precisam de presets, comportamento, estado ou resposta a eventos.

A divisão de responsabilidades é:

- **WolfStorm:** linguagem usada para descrever a interface.
- **DogRock:** traduz os elementos e prepara as informações de frontend e eventos.
- **TigerGold:** fornece presets e backend para os elementos complexos.
- **Hamster:** executa a interface e consulta o backend quando precisa resolver a ação associada a um elemento e evento.

Elementos simples podem ser traduzidos diretamente pelo DogRock. Elementos complexos podem exigir um preset fornecido pelo TigerGold ou código de backend específico.

## Fluxo documentado

O fluxo descrito na documentação legada é:

1. DogRock prepara uma tabela de eventos dos elementos, contendo identificador, evento e ação.
2. O backend gera o código Rust associado a cada Screen.
3. O Build compila o código gerado.
4. Hamster localiza o backend compilado e consulta a ação correspondente ao elemento e ao evento.

**Atenção:** os nomes físicos históricos citados no fluxo abaixo podem continuar aparecendo no repositório. A documentação de arquitetura usa TigerGold como nome atual; a migração de nomes de arquivos, diretórios, executáveis e símbolos internos deve ser tratada separadamente e verificada no código antes de ser considerada concluída.

## Compatibilidade e migração

- **[confirmado]** TigerGold é o nome atual do componente anteriormente chamado AnubisStage.
- **[confirmado]** AnubisStage é o nome intermediário, posterior a BatGalaxy.
- **[histórico]** BatGalaxy é o nome antigo.
- **[não presumir]** Não renomear automaticamente diretórios, arquivos gerados, crates, símbolos ou artefatos apenas porque o nome arquitetural mudou.
- **[pendente de verificação]** Qualquer migração física de identificadores antigos deve conferir referências no Build, DogRock, Hamster, scripts e documentação.

## Regra para documentação e código novo

Use **TigerGold** em novas descrições arquiteturais, diagramas e documentação voltada ao nome atual.

Ao mencionar referências antigas, escreva a relação explicitamente na primeira ocorrência, por exemplo: “TigerGold (anteriormente AnubisStage; antes disso, BatGalaxy)”.

Não descreva TigerGold e AnubisStage como dois integrantes diferentes da família WolfStorm.
