//! FoxHat: DSL de texto para fases 3D (README/05).
//!
//! Esta pasta contém: tipos básicos, léxico (tokens), árvore da fase e parser.
//! O validador e o formatador vêm em seguida (README/05, § 15 e § 16).
//!
//! Os arquivos de fase podem ter extensão `.rs`: o parser lê só o texto. O envoltório
//! `foxhat! { ... }` é opcional; com ele o arquivo parece Rust para o editor de código.
//! Veja os exemplos em `Exemplos/`. Esses arquivos NÃO entram na compilação.
//!
//! Como rodar os testes, a partir da RAIZ do projeto (a pasta "1_Wolf Rust"):
//!   rustc --edition 2021 --test FoxHat/FoxHat.rs -o /tmp/foxhat_testes && /tmp/foxhat_testes
//! Os testes gravam a árvore de cada exemplo em `Output/FoxHat_Parser/` (relativo à pasta onde
//! o comando roda, ou à pasta indicada pela variável de ambiente VULKANFOX_RAIZ).

#![allow(dead_code)]

#[path = "ConexãoFoxHat.rs"]
pub mod conexao_foxhat;
#[path = "FoxHatTypes.rs"]
pub mod foxhat_types;
#[path = "FoxHatLexer.rs"]
pub mod foxhat_lexer;
#[path = "FoxHatTree.rs"]
pub mod foxhat_tree;
#[path = "FoxHatParser.rs"]
pub mod foxhat_parser;
