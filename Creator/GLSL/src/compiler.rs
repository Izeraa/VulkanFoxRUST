//! 🔧 Compilador GLSL → SPIR-V usando 100% Naga (Sem CMake, Sem C++)

use naga::front::glsl::{Frontend, Options as GlslOptions};
use naga::back::spv::{Options as SpvOptions, PipelineOptions, WriterFlags};
use naga::ShaderStage;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CompileError {
    #[error("Erro de parsing GLSL: {0}")]
    ParseError(String),
    
    #[error("Erro de validação do módulo: {0}")]
    ValidationError(String),
    
    #[error("Erro ao gerar SPIR-V: {0}")]
    SpirvError(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderKind {
    Vertex,
    Fragment,
    Compute,
}

pub struct ShaderCompiler {}

impl ShaderCompiler {
    pub fn new() -> Self {
        Self {}
    }

    /// Compila uma string GLSL para um vetor de u32 (SPIR-V)
    pub fn compile(&self, source: &str, kind: ShaderKind) -> Result<Vec<u32>, CompileError> {
        // 1. Definir o estágio do shader
        let stage = match kind {
            ShaderKind::Vertex => ShaderStage::Vertex,
            ShaderKind::Fragment => ShaderStage::Fragment,
            ShaderKind::Compute => ShaderStage::Compute,
        };

        // 2. Parsear o GLSL
        let mut frontend = Frontend::default();
        let options = GlslOptions::from(stage);
        let module = frontend
            .parse(&options, source)
            .map_err(|e| CompileError::ParseError(format!("{:?}", e)))?;

        // 3. Validar o módulo Naga
        let validation_flags = naga::valid::ValidationFlags::all();
        let capabilities = naga::valid::Capabilities::all();
        let info = naga::valid::Validator::new(validation_flags, capabilities)
            .validate(&module)
            .map_err(|e| CompileError::ValidationError(format!("{:?}", e)))?;

        // 4. Gerar o SPIR-V
        // Usa ..Default::default() para evitar problemas com enums internos do Naga 
        // que mudam de nome entre versões (como ZeroInitializeWorkgroupMemoryMode)
        let spv_options = SpvOptions {
            flags: WriterFlags::DEBUG,
            ..Default::default()
        };
        
        let pipeline_options = PipelineOptions {
            shader_stage: stage,
            entry_point: "main".to_string(),
        };

        let mut writer = naga::back::spv::Writer::new(&spv_options)
            .map_err(|e| CompileError::SpirvError(format!("{:?}", e)))?;
            
        let mut words = Vec::new();
        
        // ✅ API do Naga 0.19 exige 5 argumentos: 
        // module, info, pipeline_options, debug_info (&None), words
        writer.write(&module, &info, Some(&pipeline_options), &None, &mut words)
            .map_err(|e| CompileError::SpirvError(format!("{:?}", e)))?;

        Ok(words)
    }

    // [VALIDADOR] validate_spirv saiu daqui: agora vive em src/validator.rs
}

impl Default for ShaderCompiler {
    fn default() -> Self {
        Self::new()
    }
}
