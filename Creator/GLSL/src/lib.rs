mod compiler;
mod emitter;
pub mod presets;
pub mod validator; // [VALIDADOR] módulo separado (src/validator.rs)

pub use compiler::{ShaderCompiler, ShaderKind, CompileError};
pub use emitter::{ShaderEmitter, UniformBlock, Uniform, UniformType, PushConstant, EmitError};
pub use presets::{ShaderPreset, PresetRegistry};
pub use validator::{SpirvValidationError, SPIRV_MAGIC}; // [VALIDADOR]

use std::path::{Path, PathBuf};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WolfStormError {
    #[error("Erro de compilação: {0}")]
    CompileError(#[from] CompileError),
    #[error("Pre-set não encontrado: {0:?}")]
    PresetNotFound(ShaderPreset),
    #[error("Erro de I/O: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Erro de emissão: {0}")]
    EmitError(#[from] EmitError),
    #[error("SPIR-V inválido: {0}")]
    InvalidSpirv(String),
}

pub type Result<T> = std::result::Result<T, WolfStormError>;

pub struct WolfStormGLSL {
    compiler: ShaderCompiler,
    emitter: ShaderEmitter,
    presets: PresetRegistry,
    cache: HashMap<String, Vec<u32>>,
    output_dir: PathBuf,
}

impl WolfStormGLSL {
    pub fn new() -> Self {
        Self {
            compiler: ShaderCompiler::new(),
            emitter: ShaderEmitter::new(),
            presets: PresetRegistry::default(),
            cache: HashMap::new(),
            output_dir: PathBuf::from("output/presets"),
        }
    }

    pub fn set_output_dir<P: AsRef<Path>>(&mut self, path: P) {
        self.output_dir = path.as_ref().to_path_buf();
    }

    pub fn get_preset_sources(&self, preset: ShaderPreset) -> Option<(&str, &str)> {
        self.presets.get_sources(preset)
    }

    pub fn list_presets(&self) -> Vec<ShaderPreset> {
        self.presets.list()
    }

    pub fn compile(&mut self, source: &str, kind: ShaderKind) -> Result<Vec<u32>> {
        let cache_key = format!("{:?}_{}", kind, source);
        if let Some(cached) = self.cache.get(&cache_key) {
            return Ok(cached.clone());
        }

        let spirv = self.compiler.compile(source, kind)?;
        self.cache.insert(cache_key, spirv.clone());
        Ok(spirv)
    }

    pub fn compile_preset(&mut self, preset: ShaderPreset) -> Result<(Vec<u32>, Vec<u32>)> {
        // Clona as strings para evitar conflito de borrow checker
        let sources = self.presets.get_sources(preset)
            .ok_or(WolfStormError::PresetNotFound(preset))?;
        let vert_src = sources.0.to_string();
        let frag_src = sources.1.to_string();

        let vert_spirv = self.compile(&vert_src, ShaderKind::Vertex)?;
        let frag_spirv = self.compile(&frag_src, ShaderKind::Fragment)?;

        Ok((vert_spirv, frag_spirv))
    }

    pub fn save_spirv<P: AsRef<Path>>(&self, spirv: &[u32], path: P) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes: &[u8] = bytemuck::cast_slice(spirv);
        std::fs::write(path, bytes)?;
        Ok(())
    }

    pub fn compile_all_presets(&mut self) -> Result<()> {
        std::fs::create_dir_all(&self.output_dir)?;
        for preset in self.presets.list() {
            let (vert_spirv, frag_spirv) = self.compile_preset(preset)?;
            let name = preset.as_str();
            let vert_path = self.output_dir.join(format!("{}.vert.spv", name));
            let frag_path = self.output_dir.join(format!("{}.frag.spv", name));
            self.save_spirv(&vert_spirv, vert_path)?;
            self.save_spirv(&frag_spirv, frag_path)?;
            println!("✅ Compilado: {} (vertex + fragment)", name);
        }
        Ok(())
    }

    /// [VALIDADOR] Valida um SPIR-V. Delega ao módulo separado `validator`.
    pub fn validate_spirv(spirv: &[u32]) -> Result<()> {
        validator::validate_spirv(spirv)
            .map_err(|e| WolfStormError::InvalidSpirv(e.to_string()))
    }

    pub fn emit_from_dsl(&self, element_type: &str, uniforms: &UniformBlock) -> Result<String> {
        self.emitter.emit(element_type, uniforms).map_err(Into::into)
    }
}

impl Default for WolfStormGLSL {
    fn default() -> Self {
        Self::new()
    }
}
