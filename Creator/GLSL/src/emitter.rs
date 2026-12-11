//! 📝 Emissor de GLSL a partir da DSL WolfStorm

use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum EmitError {
    #[error("Tipo de elemento desconhecido: {0}")]
    UnknownElement(String),
    
    #[error("Uniform inválido: {0}")]
    InvalidUniform(String),
}

/// Bloco de uniforms
#[derive(Debug, Clone)]
pub struct UniformBlock {
    pub name: String,
    pub uniforms: Vec<Uniform>,
}

/// Uniform individual
#[derive(Debug, Clone)]
pub struct Uniform {
    pub name: String,
    pub ty: UniformType,
    pub binding: u32,
}

#[derive(Debug, Clone)]
pub enum UniformType {
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat3,
    Mat4,
    Sampler2D,
    Int,
    Bool,
}

impl UniformType {
    fn to_glsl(&self) -> &'static str {
        match self {
            UniformType::Float => "float",
            UniformType::Vec2 => "vec2",
            UniformType::Vec3 => "vec3",
            UniformType::Vec4 => "vec4",
            UniformType::Mat3 => "mat3",
            UniformType::Mat4 => "mat4",
            UniformType::Sampler2D => "sampler2D",
            UniformType::Int => "int",
            UniformType::Bool => "bool",
        }
    }
}

/// Push constant
#[derive(Debug, Clone)]
pub struct PushConstant {
    pub name: String,
    pub ty: UniformType,
}

pub struct ShaderEmitter {
    templates: HashMap<String, String>,
}

impl ShaderEmitter {
    pub fn new() -> Self {
        let mut templates = HashMap::new();
        
        // Template base para vertex shader
        templates.insert("vertex_base".into(), r#"
#version 450
layout(location = 0) in vec2 in_pos;
layout(location = 1) in vec2 in_uv;
layout(location = 2) in vec4 in_color;

layout(location = 0) out vec2 v_uv;
layout(location = 1) out vec4 v_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float time;
    float pad;
} pc;

void main() {
    v_uv = in_uv;
    v_color = in_color;
    vec2 ndc = (in_pos / pc.screen_size) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
}
"#.into());

        Self { templates }
    }

    /// Emite GLSL para um tipo de elemento
    pub fn emit(
        &self,
        element_type: &str,
        uniforms: &UniformBlock,
    ) -> Result<String, EmitError> {
        let fragment = match element_type {
            "button" => self.emit_button(uniforms),
            "text" => self.emit_text(uniforms),
            "image" => self.emit_image(uniforms),
            "gradient" => self.emit_gradient(uniforms),
            "shadow" => self.emit_shadow(uniforms),
            "border" => self.emit_border(uniforms),
            "progress" => self.emit_progress(uniforms),
            "slider" => self.emit_slider(uniforms),
            "checkbox" => self.emit_checkbox(uniforms),
            _ => return Err(EmitError::UnknownElement(element_type.into())),
        };

        Ok(fragment?)
    }

    fn emit_button(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float hover;
    float pressed;
} pc;

layout(set = 0, binding = 0) uniform texture2D u_texture;
layout(set = 0, binding = 1) uniform sampler u_texture_sampler;

void main() {
    vec4 base_color = texture(sampler2D(u_texture, u_texture_sampler), v_uv);
    
    // Efeito hover
    vec3 hover_tint = vec3(1.1, 1.1, 1.15);
    vec3 pressed_tint = vec3(0.9, 0.9, 0.85);
    
    vec3 final_color = base_color.rgb;
    final_color = mix(final_color, final_color * hover_tint, pc.hover);
    final_color = mix(final_color, final_color * pressed_tint, pc.pressed);
    
    out_color = vec4(final_color, base_color.a) * v_color;
}
"#.into())
    }

    fn emit_text(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(set = 0, binding = 0) uniform texture2D u_atlas;
layout(set = 0, binding = 1) uniform sampler u_atlas_sampler;

void main() {
    float alpha = texture(sampler2D(u_atlas, u_atlas_sampler), v_uv).r;
    
    // Suavização de borda (SDF-like)
    float edge = smoothstep(0.4, 0.6, alpha);
    
    out_color = vec4(v_color.rgb, v_color.a * edge);
}
"#.into())
    }

    fn emit_image(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(set = 0, binding = 0) uniform texture2D u_texture;
layout(set = 0, binding = 1) uniform sampler u_texture_sampler;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float opacity;
    float fit_mode;
} pc;

void main() {
    vec4 tex_color = texture(sampler2D(u_texture, u_texture_sampler), v_uv);
    out_color = tex_color * v_color * vec4(1.0, 1.0, 1.0, pc.opacity);
}
"#.into())
    }

    fn emit_gradient(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float angle;
    float type;  // 0 = linear, 1 = radial
} pc;

layout(set = 0, binding = 0) uniform Gradient {
    vec4 color_start;
    vec4 color_end;
} u_gradient;

void main() {
    float t;
    if (pc.type < 0.5) {
        // Gradiente linear
        float rad = radians(pc.angle);
        vec2 dir = vec2(cos(rad), sin(rad));
        t = dot(v_uv - 0.5, dir) + 0.5;
    } else {
        // Gradiente radial
        t = length(v_uv - 0.5) * 2.0;
    }
    
    t = clamp(t, 0.0, 1.0);
    vec4 color = mix(u_gradient.color_start, u_gradient.color_end, t);
    
    out_color = color * v_color;
}
"#.into())
    }

    fn emit_shadow(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float blur_radius;
    float opacity;
} pc;

void main() {
    // Sombra gaussiana simples
    vec2 center = vec2(0.5);
    float dist = length(v_uv - center);
    float shadow = 1.0 - smoothstep(0.0, pc.blur_radius, dist);
    
    out_color = vec4(0.0, 0.0, 0.0, shadow * pc.opacity) * v_color;
}
"#.into())
    }

    fn emit_border(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float border_width;
    float border_radius;
} pc;

layout(set = 0, binding = 0) uniform Border {
    vec4 border_color;
} u_border;

float rounded_box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 p = v_uv * 2.0 - 1.0;
    float d = rounded_box(p, vec2(1.0), pc.border_radius);
    
    float border = smoothstep(pc.border_width, pc.border_width + 0.01, -d);
    float inside = smoothstep(0.01, 0.0, -d);
    
    vec4 color = mix(u_border.border_color, vec4(0.0), border);
    out_color = color * v_color * inside;
}
"#.into())
    }

    fn emit_progress(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float progress;
    float indeterminate;
} pc;

layout(set = 0, binding = 0) uniform Progress {
    vec4 bg_color;
    vec4 fill_color;
} u_progress;

void main() {
    float fill_width = pc.progress;
    
    // Modo indeterminado (animação)
    if (pc.indeterminate > 0.5) {
        float t = fract(pc.progress * 2.0);
        fill_width = smoothstep(0.0, 0.3, t) * (1.0 - smoothstep(0.7, 1.0, t));
    }
    
    vec4 color = v_uv.x < fill_width ? u_progress.fill_color : u_progress.bg_color;
    out_color = color * v_color;
}
"#.into())
    }

    fn emit_slider(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float value;
    float hover;
} pc;

layout(set = 0, binding = 0) uniform Slider {
    vec4 track_color;
    vec4 fill_color;
    vec4 thumb_color;
} u_slider;

void main() {
    vec4 color = u_slider.track_color;
    
    // Track preenchido
    if (v_uv.x < pc.value) {
        color = u_slider.fill_color;
    }
    
    // Thumb (bolinha)
    float thumb_x = pc.value;
    float thumb_dist = abs(v_uv.x - thumb_x);
    float thumb_y = abs(v_uv.y - 0.5);
    float thumb_radius = 0.15;
    
    if (thumb_dist < thumb_radius && thumb_y < thumb_radius) {
        float d = length(vec2(thumb_dist, thumb_y));
        if (d < thumb_radius) {
            color = u_slider.thumb_color;
            // Efeito hover
            color.rgb *= 1.0 + pc.hover * 0.1;
        }
    }
    
    out_color = color * v_color;
}
"#.into())
    }

    fn emit_checkbox(&self, _uniforms: &UniformBlock) -> Result<String, EmitError> {
        Ok(r#"
#version 450
layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;
layout(location = 0) out vec4 out_color;

layout(push_constant) uniform Push {
    vec2 screen_size;
    float checked;
    float hover;
} pc;

layout(set = 0, binding = 0) uniform Checkbox {
    vec4 bg_color;
    vec4 check_color;
    vec4 border_color;
} u_checkbox;

void main() {
    vec4 color = u_checkbox.bg_color;
    
    // Borda
    float border = 0.05;
    if (v_uv.x < border || v_uv.x > 1.0 - border ||
        v_uv.y < border || v_uv.y > 1.0 - border) {
        color = u_checkbox.border_color;
    }
    
    // Check mark (✓)
    if (pc.checked > 0.5) {
        vec2 p = v_uv * 2.0 - 1.0;
        
        // Linha 1 do check
        float line1 = abs(p.x + p.y) / 1.414;
        if (p.x < 0.0 && p.y > -0.5 && line1 < 0.15) {
            color = u_checkbox.check_color;
        }
        
        // Linha 2 do check
        float line2 = abs(p.x - p.y * 2.0 + 0.5) / 2.236;
        if (p.x > -0.2 && p.y < 0.3 && line2 < 0.15) {
            color = u_checkbox.check_color;
        }
    }
    
    // Hover
    color.rgb *= 1.0 + pc.hover * 0.05;
    
    out_color = color * v_color;
}
"#.into())
    }
}

impl Default for ShaderEmitter {
    fn default() -> Self {
        Self::new()
    }
}
