//! The picture's last stage. The level is drawn to a texture, and one shader
//! puts it on the screen: lights in the dark, a glow around what is bright,
//! shock waves that bend the image, colours that follow the mood. The HUD is
//! drawn after it, untouched.
//!
//! Without the shader (a driver that refuses it) the level is drawn straight
//! to the screen and the game plays the same.

use std::cell::RefCell;

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

use super::lights::{Light, MAX_LIGHTS};

/// Shock waves shown at once.
pub const MAX_WAVES: usize = 4;

/// A ring going out from a point, in screen pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ring {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    /// How far it bends the image, in pixels.
    pub push: f32,
}

/// What the shader is told for a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The light everywhere, per channel: 1 is as drawn.
    pub ambient: [f32; 3],
    pub lights: Vec<Light>,
    pub rings: Vec<Ring>,
    /// The colour the edges of the screen take, and how much of it.
    pub edge: [f32; 4],
    /// 0 grey, 1 as drawn, more is richer.
    pub saturation: f32,
    /// How far red and blue part at the edges, in pixels.
    pub split: f32,
    /// The glow around bright things.
    pub glow: f32,
    /// A push of every colour towards gold.
    pub warmth: f32,
}

/// The render target and the shader. Needs the window.
pub struct Stage {
    material: Option<Material>,
    /// Paints a sprite's shape in the one colour it is drawn with.
    shape: Option<Material>,
    /// Made for the window's size, and again when it changes.
    target: RefCell<Option<RenderTarget>>,
}

impl Stage {
    pub fn load() -> Self {
        let uniform = UniformDesc::new;
        let params = MaterialParams {
            uniforms: vec![
                uniform("Screen", UniformType::Float4),
                uniform("Ambient", UniformType::Float4),
                uniform("Edge", UniformType::Float4),
                uniform("Grade", UniformType::Float4),
                uniform("Lights", UniformType::Float4).array(MAX_LIGHTS),
                uniform("Tints", UniformType::Float4).array(MAX_LIGHTS),
                uniform("Rings", UniformType::Float4).array(MAX_WAVES),
            ],
            ..Default::default()
        };
        let source = ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        };
        let material = load_material(source, params)
            .map_err(|err| eprintln!("effects: {err}; drawing without them"))
            .ok();
        let source = ShaderSource::Glsl {
            vertex: SHAPE_VERTEX,
            fragment: SHAPE_FRAGMENT,
        };
        let blend = BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        );
        let params = MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(blend),
                ..Default::default()
            },
            ..Default::default()
        };
        let shape = load_material(source, params)
            .map_err(|err| eprintln!("effects: {err}; drawing without shapes"))
            .ok();
        Self {
            material,
            shape,
            target: RefCell::new(None),
        }
    }

    /// Runs `draw` with sprites reduced to plain coloured shapes, or as they
    /// are if the driver refuses that.
    pub fn in_shapes(&self, draw: impl FnOnce()) {
        if let Some(shape) = &self.shape {
            gl_use_material(shape);
        }
        draw();
        gl_use_default_material();
    }

    /// From here to [`Stage::show`], what is drawn goes to the texture.
    /// Coordinates are the screen's, as ever.
    pub fn open(&self, screen_w: f32, screen_h: f32) {
        if self.material.is_none() {
            return;
        }
        let (w, h) = (screen_w.max(1.0), screen_h.max(1.0));
        let mut target = self.target.borrow_mut();
        let fits = |t: &RenderTarget| t.texture.width() == w && t.texture.height() == h;
        if !target.as_ref().is_some_and(fits) {
            let fresh = render_target(w as u32, h as u32);
            fresh.texture.set_filter(FilterMode::Linear);
            *target = Some(fresh);
        }
        set_camera(&Camera2D {
            // Upright in the texture: its first row is the screen's top.
            zoom: vec2(2.0 / w, 2.0 / h),
            target: vec2(w * 0.5, h * 0.5),
            render_target: target.clone(),
            ..Default::default()
        });
    }

    /// Puts the texture on the screen, as `look` says.
    pub fn show(&self, look: &Look, screen_w: f32, screen_h: f32) {
        let Some(material) = &self.material else {
            return;
        };
        set_default_camera();
        let target = self.target.borrow();
        let Some(target) = target.as_ref() else {
            return;
        };
        let lit = look.lights.len().min(MAX_LIGHTS);
        let [r, g, b] = look.ambient;
        material.set_uniform("Screen", [screen_w, screen_h, lit as f32, 0.0]);
        material.set_uniform("Ambient", [r, g, b, look.warmth]);
        material.set_uniform("Edge", look.edge);
        material.set_uniform("Grade", [look.saturation, look.split, look.glow, 0.0]);
        let mut lights = [Vec4::ZERO; MAX_LIGHTS];
        let mut tints = [Vec4::ZERO; MAX_LIGHTS];
        for (i, light) in look.lights.iter().take(MAX_LIGHTS).enumerate() {
            lights[i] = vec4(light.x, light.y, light.radius.max(1.0), 0.0);
            tints[i] = Vec3::from(light.tint).extend(0.0);
        }
        let mut rings = [Vec4::ZERO; MAX_WAVES];
        for (slot, ring) in rings.iter_mut().zip(&look.rings) {
            *slot = vec4(ring.x, ring.y, ring.radius, ring.push);
        }
        material.set_uniform_array("Lights", &lights[..]);
        material.set_uniform_array("Tints", &tints[..]);
        material.set_uniform_array("Rings", &rings[..]);

        gl_use_material(material);
        draw_texture_ex(
            &target.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_w, screen_h)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}";

const SHAPE_VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}";

const SHAPE_FRAGMENT: &str = "#version 100
precision lowp float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(color.rgb, color.a * texture2D(Texture, uv).a);
}";

/// The array sizes are [`MAX_LIGHTS`] and [`MAX_WAVES`]; a test holds them
/// equal.
const FRAGMENT: &str = "#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec4 Screen;
uniform vec4 Ambient;
uniform vec4 Edge;
uniform vec4 Grade;
uniform vec4 Lights[24];
uniform vec4 Tints[24];
uniform vec4 Rings[4];

vec3 bright(vec2 at) {
    vec3 c = texture2D(Texture, at).rgb;
    float peak = max(c.r, max(c.g, c.b));
    float low = min(c.r, min(c.g, c.b));
    // Saturated and light: gold, fire, magic; not clouds or snow.
    return c * smoothstep(0.75, 1.0, peak) * smoothstep(0.25, 0.6, peak - low);
}

void main() {
    vec2 size = Screen.xy;
    vec2 p = uv * size;

    // Shock waves: a narrow ring that pushes the image outwards.
    vec2 bend = vec2(0.0);
    float band = size.y * 0.07;
    for (int i = 0; i < 4; i++) {
        vec4 ring = Rings[i];
        if (ring.w > 0.0) {
            vec2 d = p - ring.xy;
            float r = max(length(d), 1.0);
            float off = (r - ring.z) / band;
            if (abs(off) < 1.0) {
                bend += d / r * (0.5 + 0.5 * cos(off * 3.14159)) * ring.w;
            }
        }
    }
    vec2 at = (p - bend) / size;

    // Red and blue part, more so towards the edges.
    vec2 split = (uv - 0.5) * 2.0 * Grade.y / size;
    vec3 c = texture2D(Texture, at).rgb;
    if (Grade.y > 0.01) {
        c.r = texture2D(Texture, at + split).r;
        c.b = texture2D(Texture, at - split).b;
    }

    // The dark, and the lights in it, in soft steps like the rest of the art.
    vec3 light = Ambient.rgb;
    for (int i = 0; i < 24; i++) {
        if (float(i) >= Screen.z) break;
        vec2 d = (p - Lights[i].xy) / Lights[i].z;
        float fall = clamp(1.0 - dot(d, d), 0.0, 1.0);
        fall = mix(fall, floor(fall * 6.0 + 0.5) / 6.0, 0.5);
        light += Tints[i].rgb * fall * fall;
    }
    // A little of it hangs in the air, where there is nothing to light.
    c = c * min(light, vec3(1.15)) + (light - Ambient.rgb) * 0.09;

    if (Grade.z > 0.01) {
        vec2 r = vec2(size.y / 180.0) / size;
        vec3 halo = bright(at + r * vec2(1.0, 0.0)) + bright(at - r * vec2(1.0, 0.0))
            + bright(at + r * vec2(0.0, 1.0)) + bright(at - r * vec2(0.0, 1.0))
            + bright(at + r * vec2(1.5, 1.5)) + bright(at - r * vec2(1.5, 1.5))
            + bright(at + r * vec2(1.5, -1.5)) + bright(at - r * vec2(1.5, -1.5));
        // Where it is already bright there is little to add: coins keep their
        // face.
        c += halo * 0.125 * Grade.z * (1.0 - clamp(c, 0.0, 1.0)) * 1.6;
    }

    float grey = dot(c, vec3(0.299, 0.587, 0.114));
    c = mix(vec3(grey), c, Grade.x);
    c *= vec3(1.0 + Ambient.a, 1.0 + Ambient.a * 0.4, 1.0 - Ambient.a * 0.6);

    vec2 e = (uv - 0.5) * 2.0;
    float edge = smoothstep(0.45, 1.5, dot(e, e)) * Edge.a;
    c = mix(c, Edge.rgb, edge);
    gl_FragColor = vec4(c, 1.0);
}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_has_room_for_every_light_and_wave() {
        for name in ["Lights", "Tints"] {
            assert!(FRAGMENT.contains(&format!("{name}[{MAX_LIGHTS}]")));
        }
        assert!(FRAGMENT.contains(&format!("Rings[{MAX_WAVES}]")));
        assert!(FRAGMENT.contains(&format!("i < {MAX_LIGHTS};")));
        assert!(FRAGMENT.contains(&format!("i < {MAX_WAVES};")));
    }
}
