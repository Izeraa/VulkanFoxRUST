//! Hamster — caminhos dinâmicos. Portado de Hamster_Paths.c/h.
//!
//! Descobre a pasta do executável em tempo de execução e monta todos os caminhos a partir dela.
//! O programa pode ser rodado de QUALQUER diretório: nada depende do diretório atual, de links
//! simbólicos nem de variáveis de ambiente.
//!
//! Dois layouts:
//! - PADRÃO (2D/3D): `Libraries/FrontEnd/...`, `Libraries/BackEnd/...`, `Libraries/fonts/...`
//! - PLANO (1D/9L): sem a pasta Libraries; os artefatos ficam em `Screen/0/FrontEnd/...`,
//!   `fonts/` e `conf/`. É usado quando `Libraries/FrontEnd/FrontEnd_Vulkan.txt` não existe.
//!
//! Diferenças em relação ao C: os caminhos são `PathBuf` (não há malloc/free nem "falha ao
//! alocar"), e o modelo `Module%u.bin` virou `module_path(id)`.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

/// Todos os caminhos da engine
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paths {
    /// Pasta do executável (ex.: /media/HDY/.../Output)
    pub root: PathBuf,

    // FrontEnd
    /// FrontEnd_Vulkan.txt: schema dos elementos (gerado pelo WolfTranslate)
    pub vulkan: PathBuf,
    /// FrontEnd_Wayland.txt: handlers de eventos
    pub wayland: PathBuf,
    pub style: PathBuf,
    pub vert_spv: PathBuf,
    pub frag_spv: PathBuf,
    pub textfrag_spv: PathBuf,
    pub presets_dir: PathBuf,
    /// Shader de vértices 3D
    pub mesh3d_vert_spv: PathBuf,
    /// Shader de fragmentos 3D (sem luz)
    pub unlit_frag_spv: PathBuf,

    // BackEnd
    pub backend_bin: PathBuf,
    pub extras_bin: PathBuf,
    pub basic_bin: PathBuf,
    pub eagleheart_bin: PathBuf,
    pub dbheart_bin: PathBuf,
    pub rabbit_txt: PathBuf,
    pub rabbit_db: PathBuf,
    /// Pasta dos módulos dinâmicos (Module1.bin, Module2.bin, ...)
    pub backend_dir: PathBuf,

    // Fontes e configuração
    pub font: PathBuf,
    pub emoji_font: PathBuf,
    pub conf_dir: PathBuf,

    // Pastas de dados
    pub screen_base: PathBuf,
    pub filebox_dir: PathBuf,
    pub music_dir: PathBuf,
}

impl Paths {
    /// Descobre a pasta do executável (via /proc/self/exe) e monta os caminhos
    pub fn discover() -> io::Result<Paths> {
        let exe = std::env::current_exe()?;
        let pasta = exe.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("caminho do executável inválido: {}", exe.display()),
            )
        })?;
        Ok(Paths::for_root(pasta))
    }

    /// Monta os caminhos de uma pasta raiz: layout padrão, ou plano se a pasta Libraries
    /// não tiver o FrontEnd_Vulkan.txt.
    pub fn for_root(root: &Path) -> Paths {
        let padrao = Paths::standard(root);
        if File::open(&padrao.vulkan).is_ok() {
            padrao
        } else {
            Paths::flat(root)
        }
    }

    /// Layout padrão (2D/3D)
    pub fn standard(root: &Path) -> Paths {
        let j = |sub: &str| root.join(sub);
        Paths {
            root: root.to_path_buf(),
            vulkan: j("Libraries/FrontEnd/FrontEnd_Vulkan.txt"),
            wayland: j("Libraries/FrontEnd/FrontEnd_Wayland.txt"),
            style: j("Libraries/FrontEnd/Style.txt"),
            vert_spv: j("Libraries/FrontEnd/shaders/ghost.vert.spv"),
            frag_spv: j("Libraries/FrontEnd/shaders/ghost.frag.spv"),
            textfrag_spv: j("Libraries/FrontEnd/shaders/ghost.textfrag.spv"),
            presets_dir: j("Libraries/FrontEnd/shaders/presets"),
            mesh3d_vert_spv: j("Libraries/FrontEnd/shaders/mesh3d.vert.spv"),
            unlit_frag_spv: j("Libraries/FrontEnd/shaders/unlit.frag.spv"),
            backend_bin: j("Libraries/BackEnd/BackEnD.bin"),
            extras_bin: j("Libraries/BackEnd/Extras.bin"),
            basic_bin: j("Libraries/BackEnd/Basic.bin"),
            eagleheart_bin: j("Libraries/BackEnd/egleheart.bin"),
            dbheart_bin: j("Libraries/BackEnd/DBHEART.bin"),
            rabbit_txt: j("Libraries/BackEnd/rabbit.txt"),
            rabbit_db: j("Libraries/BackEnd/rabbit.sqlite"),
            backend_dir: j("Libraries/BackEnd"),
            font: j("Libraries/fonts/Comfortaa-Bold.ttf"),
            emoji_font: j("Libraries/fonts/Emoji.ttf"),
            conf_dir: j("Libraries/conf"),
            screen_base: j("Screen"),
            filebox_dir: j("Filebox"),
            music_dir: j("Music"),
        }
    }

    /// Layout plano (1D/9L): os artefatos ficam em Screen/0/FrontEnd, fonts/ e conf/.
    /// O BackEnd, o Screen, o Filebox e o Music ficam onde estavam no layout padrão.
    pub fn flat(root: &Path) -> Paths {
        let j = |sub: &str| root.join(sub);
        Paths {
            vulkan: j("Screen/0/FrontEnd/FrontEnd_Vulkan.txt"),
            wayland: j("Screen/0/FrontEnd/FrontEnd_Wayland.txt"),
            style: j("Screen/0/FrontEnd/Style.txt"),
            vert_spv: j("Screen/0/FrontEnd/shaders/ghost.vert.spv"),
            frag_spv: j("Screen/0/FrontEnd/shaders/ghost.frag.spv"),
            textfrag_spv: j("Screen/0/FrontEnd/shaders/ghost.textfrag.spv"),
            presets_dir: j("Screen/0/FrontEnd/shaders/presets"),
            mesh3d_vert_spv: j("Screen/0/FrontEnd/shaders/mesh3d.vert.spv"),
            unlit_frag_spv: j("Screen/0/FrontEnd/shaders/unlit.frag.spv"),
            font: j("fonts/Comfortaa-Bold.ttf"),
            emoji_font: j("fonts/Emoji.ttf"),
            conf_dir: j("conf"),
            ..Paths::standard(root)
        }
    }

    /// Caminho de um arquivo de uma screen. Ex.: `screen_path(0, "FrontEnd/FrontEnd_Vulkan.txt")`
    /// → `<root>/Screen/0/FrontEnd/FrontEnd_Vulkan.txt`
    pub fn screen_path(&self, screen_id: u32, arquivo: &str) -> PathBuf {
        self.screen_base.join(screen_id.to_string()).join(arquivo)
    }

    /// Caminho de um módulo dinâmico. O id começa em 0, mas os arquivos em 1:
    /// `module_path(0)` → `Module1.bin`, `module_path(1)` → `Module2.bin`.
    pub fn module_path(&self, module_id: u32) -> PathBuf {
        self.backend_dir.join(format!("Module{}.bin", module_id + 1))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn pasta_temp(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("hamster_paths_{}_{}", std::process::id(), nome));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn layout_padrao() {
        let p = Paths::standard(Path::new("/app"));
        assert_eq!(p.root, Path::new("/app"));
        assert_eq!(p.vulkan, Path::new("/app/Libraries/FrontEnd/FrontEnd_Vulkan.txt"));
        assert_eq!(p.textfrag_spv, Path::new("/app/Libraries/FrontEnd/shaders/ghost.textfrag.spv"));
        assert_eq!(p.presets_dir, Path::new("/app/Libraries/FrontEnd/shaders/presets"));
        assert_eq!(p.mesh3d_vert_spv, Path::new("/app/Libraries/FrontEnd/shaders/mesh3d.vert.spv"));
        assert_eq!(p.backend_bin, Path::new("/app/Libraries/BackEnd/BackEnD.bin"));
        assert_eq!(p.font, Path::new("/app/Libraries/fonts/Comfortaa-Bold.ttf"));
        assert_eq!(p.conf_dir, Path::new("/app/Libraries/conf"));
        assert_eq!(p.screen_base, Path::new("/app/Screen"));
        assert_eq!(p.filebox_dir, Path::new("/app/Filebox"));
        assert_eq!(p.music_dir, Path::new("/app/Music"));
    }

    #[test]
    fn layout_plano_so_troca_o_front_end_as_fontes_e_a_config() {
        let p = Paths::flat(Path::new("/app"));
        assert_eq!(p.vulkan, Path::new("/app/Screen/0/FrontEnd/FrontEnd_Vulkan.txt"));
        assert_eq!(p.vert_spv, Path::new("/app/Screen/0/FrontEnd/shaders/ghost.vert.spv"));
        assert_eq!(p.unlit_frag_spv, Path::new("/app/Screen/0/FrontEnd/shaders/unlit.frag.spv"));
        assert_eq!(p.font, Path::new("/app/fonts/Comfortaa-Bold.ttf"));
        assert_eq!(p.conf_dir, Path::new("/app/conf"));
        // o resto continua como no layout padrão
        assert_eq!(p.backend_bin, Path::new("/app/Libraries/BackEnd/BackEnD.bin"));
        assert_eq!(p.screen_base, Path::new("/app/Screen"));
    }

    #[test]
    fn escolhe_o_layout_pelo_frontend_da_libraries() {
        // sem Libraries/FrontEnd/FrontEnd_Vulkan.txt: plano
        let sem = pasta_temp("sem");
        let p = Paths::for_root(&sem);
        assert_eq!(p.vulkan, sem.join("Screen/0/FrontEnd/FrontEnd_Vulkan.txt"));

        // com o arquivo: padrão
        let com = pasta_temp("com");
        fs::create_dir_all(com.join("Libraries/FrontEnd")).unwrap();
        fs::write(com.join("Libraries/FrontEnd/FrontEnd_Vulkan.txt"), "x").unwrap();
        let p = Paths::for_root(&com);
        assert_eq!(p.vulkan, com.join("Libraries/FrontEnd/FrontEnd_Vulkan.txt"));
        assert_eq!(p.font, com.join("Libraries/fonts/Comfortaa-Bold.ttf"));

        let _ = fs::remove_dir_all(&sem);
        let _ = fs::remove_dir_all(&com);
    }

    #[test]
    fn caminho_de_screen_e_de_modulo() {
        let p = Paths::standard(Path::new("/app"));
        assert_eq!(
            p.screen_path(2, "FrontEnd/FrontEnd_Vulkan.txt"),
            Path::new("/app/Screen/2/FrontEnd/FrontEnd_Vulkan.txt")
        );
        assert_eq!(p.module_path(0), Path::new("/app/Libraries/BackEnd/Module1.bin"));
        assert_eq!(p.module_path(1), Path::new("/app/Libraries/BackEnd/Module2.bin"));
    }

    #[test]
    fn descobre_a_pasta_do_executavel() {
        let p = Paths::discover().unwrap();
        assert!(p.root.is_dir());
        assert!(p.screen_base.starts_with(&p.root));
    }
}
