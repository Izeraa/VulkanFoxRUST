# AnubisStage — documentação histórica

> **Nome atual do componente: [TigerGold](../TigerGold.md).**
>
> **Atenção:** o papel de backend de eventos/presets descrito neste arquivo é histórico. A definição arquitetural atual do TigerGold é traduzir código JavaScript ou C para Rust e compilar o resultado.
>
> Este arquivo preserva a documentação escrita quando o componente ainda era chamado AnubisStage. AnubisStage não é um backend separado de TigerGold.

O AnubisStage é o nome intermediário do backend dos elementos WolfStorm. Antes dele, o componente era chamado BatGalaxy. O nome arquitetural atual é **TigerGold**.

## Elementos complexos

Para elementos complexos, o componente fornece presets ou o backend necessário ao elemento.

Elemento simples pode ser traduzido diretamente pelo DogRock. Elemento complexo, que precisa de comportamento, estado ou resposta, recebe suporte do backend: um preset pronto ou um backend específico.

## Fluxo descrito nesta documentação histórica

O DogRock entrega ao backend a tabela de eventos dos elementos: `id`, evento e ação.

Na implementação descrita originalmente, o backend gera o arquivo `AnubisStage.rs` de cada Screen, e o Build compila esse código para `AnubisStage.bin`. A Hamster procura esse backend e consulta qual ação responde a cada elemento e evento.

**Esses nomes de arquivo e artefato são referências históricas da implementação documentada.** A atualização do nome arquitetural para TigerGold não comprova que os caminhos e identificadores internos já tenham sido renomeados. Consulte [TigerGold.md](../TigerGold.md) para a identidade atual e as regras de migração.

## Divisão de trabalho histórica

A lista abaixo descreve a divisão registrada na época em que o componente se chamava AnubisStage. Ela não substitui a responsabilidade atual documentada em `../TigerGold.md`.



- **WolfStorm:** linguagem que o autor utiliza para descrever a interface.
- **DogRock:** traduz os elementos e prepara o frontend.
- **TigerGold:** nome atual do componente responsável pelos presets e pelo backend dos elementos complexos.
- **Build:** copia e monta os componentes necessários conforme o modo.
- **Hamster:** executa a interface e utiliza o backend quando necessário.

## Histórico de nomes

`BatGalaxy` → `AnubisStage` → **`TigerGold`**

Os nomes anteriores devem ser mantidos em registros históricos e referências de compatibilidade, mas não devem ser apresentados como componentes independentes.
