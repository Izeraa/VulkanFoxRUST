// ============================================================================
// 12. FUNÇÕES EXPORTADAS — HIT-TEST 3D (raycast)
// ============================================================================

/// Hit-test 3D (raycast).
/// Chamado pelo Hamster quando o clique não acertou a UI 2D.
/// Retorna o nome do boneco 3D atingido, ou NULL se nenhum.
/// O ponteiro retornado é válido até a próxima chamada.
#[no_mangle]
pub extern "C" fn foxhat3d_hit_test_3d(
    mouse_x: f32,
    mouse_y: f32,
    camera_name: *const c_char,
) -> *const c_char {
    if camera_name.is_null() {
        return std::ptr::null();
    }

    let camera_str = match unsafe { CStr::from_ptr(camera_name) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null(),
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return std::ptr::null(),
    };

    // Obter dimensões da janela (do Hamster via FFI)
    let largura = unsafe { hw_context_get_width(std::ptr::null_mut()) };
    let altura = unsafe { hw_context_get_height(std::ptr::null_mut()) };
    
    if largura == 0 || altura == 0 {
        return std::ptr::null();
    }

    // Executar raycast 3D
    let resultado = m.cena.raycast_3d(mouse_x, mouse_y, largura, altura, camera_str);
    
    match resultado {
        Some(id) => {
            // Guardar o ID para retornar ponteiro estável
            m.ultimo_hit = Some(id.clone());
            
            // Converter para CString e retornar ponteiro
            match CString::new(id) {
                Ok(cs) => cs.into_raw() as *const c_char,
                Err(_) => std::ptr::null(),
            }
        }
        None => {
            m.ultimo_hit = None;
            std::ptr::null()
        }
    }
}