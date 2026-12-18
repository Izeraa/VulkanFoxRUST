//! Conexão EagleHeart: o telefone do EagleHeart com o Build.rs.
//!
//! EagleHeart transforma 3D em SVG/PNG em camadas nomeadas por layer,
//! guardadas na pasta do sujeito no Filebox, para o jogo ficar
//! progressivamente mais leve enquanto roda — com opção nas
//! configurações para a engine não fazer isso.

/// Nome desta conexão
pub const NOME: &str = "EagleHeart";
pub const PASTA: &str = "Creator/EagleHeart";
pub const PAPEL: &str = "Assa o 3D em camadas SVG/PNG nomeadas por layer, guardadas no Filebox, para o jogo compor leve e o 3DMAX editar vídeo";
pub const ESTADO: &str = "ideia registrada no README; implementação é o próximo degrau";
pub const RECEBE_DE: &[&str] = &["FoxHat", "LynxLogic"];
pub const ENTREGA_PARA: &[&str] = &["Filebox", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
