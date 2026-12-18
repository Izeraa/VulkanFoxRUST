//! ScriptTree: árvore da lógica JavaScript (somente campos, sem lógica).
//!
//! Regras:
//! - Um trabalho por arquivo: cada módulo importante tem a sua struct,
//!   a árvore só junta as peças declaradas.
//! - A árvore não traduz nem executa nada; só o tradutor (LynxLogic)
//!   diz o que cada peça é e como funciona.

#[path = "ScriptVariables.rs"]
pub mod variables;
#[path = "ScriptOperators.rs"]
pub mod operators;
#[path = "ScriptControlStructuresAndLoops.rs"]
pub mod control;
#[path = "ScriptFunctions.rs"]
pub mod functions;
#[path = "ScriptObjectOrientedProgramming.rs"]
pub mod classes;
#[path = "ScriptAsynchronousProgramming.rs"]
pub mod asynchronous;
#[path = "ScriptElements.rs"]
pub mod elements;

// ============================================================================
// < Peça e árvore >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Variable(variables::Variable),
    Control(control::ControlStructure),
    Function(functions::Function),
    Class(classes::Class),
    AsyncFunction(asynchronous::AsyncFunction),
    ElementBlock(elements::ElementBlock),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LogicTree {
    pub statements: Vec<Statement>,
}
