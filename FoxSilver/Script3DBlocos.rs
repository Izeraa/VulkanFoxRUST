//! Script3DBlocos: catálogo dos blocos estruturais da DSL Script3D.
//!
//! Blocos organizam a cena e o tempo; não são comandos de ação dos subjects.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockDefinition {
    pub name: &'static str,
    pub description: &'static str,
}

pub const LAYER_BLOCK: BlockDefinition = BlockDefinition {
    name: "layer",
    description: "Organiza uma parte da cena em uma layer.",
};

pub const TIME_BLOCK: BlockDefinition = BlockDefinition {
    name: "time",
    description: "Define o instante em que os comandos do bloco acontecem.",
};

pub const BLOCKS: &[BlockDefinition] = &[LAYER_BLOCK, TIME_BLOCK];

pub fn find_block(name: &str) -> Option<&'static BlockDefinition> {
    BLOCKS.iter().find(|block| block.name == name)
}
