//! ScriptTree: a arvore tipada da logica JavaScript, como a
//! Script3DTree3D e para o script3d. Um trabalho por arquivo:
//! cada modulo importante tem a sua struct, a arvore junta tudo.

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
