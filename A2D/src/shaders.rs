//! Validated WGSL fragment shaders and their per-resource uniform state.
use crate::images::{Table, TextureResource};
use std::sync::Arc;

const SHADER_KIND: u8 = 13;
pub const UNIFORM_SLOTS: usize = 16;

/// WGSL appended after A2D's fixed vertex and binding declarations.
pub const WGSL_PREFIX: &str = r#"
struct A2DVertexInput { @location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32> };
struct A2DVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32> };
struct A2DUniforms { values: array<vec4<f32>, 16>, };
@group(0) @binding(0) var texture0: texture_2d<f32>;
@group(0) @binding(1) var sampler0: sampler;
@group(1) @binding(0) var<uniform> a2d: A2DUniforms;
@group(1) @binding(1) var extra_texture: texture_2d<f32>;
@group(1) @binding(2) var extra_sampler: sampler;
@vertex fn vs_main(v: A2DVertexInput) -> A2DVertexOutput { var o: A2DVertexOutput; o.position=vec4<f32>(v.position,0.0,1.0); o.uv=v.uv; o.color=v.color; return o; }
"#;

#[derive(Debug, Clone)]
pub struct ShaderSnapshot {
    pub id: i64,
    pub source: Arc<str>,
    pub uniforms: [[f32; 4]; UNIFORM_SLOTS],
    pub texture: Option<TextureResource>,
}

#[derive(Debug, Clone)]
struct ShaderResource {
    source: Arc<str>,
    uniforms: [[f32; 4]; UNIFORM_SLOTS],
    texture: Option<TextureResource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderError {
    InvalidHandle,
    InvalidSlot,
    NonFiniteValue,
    InvalidSource,
}

#[derive(Debug)]
pub(crate) struct ShaderStore {
    items: Table<ShaderResource>,
}
impl Default for ShaderStore {
    fn default() -> Self {
        Self {
            items: Table::new(SHADER_KIND),
        }
    }
}

impl ShaderStore {
    pub fn create(&mut self, source: String) -> Result<i64, String> {
        if source.trim().is_empty() {
            return Err("WGSL shader source is empty".into());
        }
        let complete = format!("{}\n{}", WGSL_PREFIX, source);
        let module = naga::front::wgsl::parse_str(&complete)
            .map_err(|e| format!("WGSL parse failed: {}", e.emit_to_string(&complete)))?;
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .map_err(|e| format!("WGSL validation failed: {e}"))?;
        if !module
            .entry_points
            .iter()
            .any(|entry| entry.name == "fs_main" && entry.stage == naga::ShaderStage::Fragment)
        {
            return Err("WGSL shader must define a fragment entry point named fs_main".into());
        }
        let id = self.items.insert(ShaderResource {
            source: Arc::from(source),
            uniforms: [[0.0; 4]; UNIFORM_SLOTS],
            texture: None,
        });
        tracing::debug!(shader = id, "loaded WGSL shader");
        Ok(id)
    }
    pub fn destroy(&mut self, id: i64) -> Result<(), ShaderError> {
        self.items
            .remove(id)
            .map(|_| {
                tracing::debug!(shader = id, "unloaded WGSL shader");
            })
            .ok_or(ShaderError::InvalidHandle)
    }
    pub fn snapshot(&self, id: i64) -> Result<ShaderSnapshot, ShaderError> {
        let s = self.items.get(id).ok_or(ShaderError::InvalidHandle)?;
        Ok(ShaderSnapshot {
            id,
            source: s.source.clone(),
            uniforms: s.uniforms,
            texture: s.texture.clone(),
        })
    }
    fn resource_mut(&mut self, id: i64) -> Result<&mut ShaderResource, ShaderError> {
        self.items.get_mut(id).ok_or(ShaderError::InvalidHandle)
    }
    pub fn set_float(&mut self, id: i64, slot: i64, value: f32) -> Result<(), ShaderError> {
        let slot = checked_slot(slot)?;
        if !value.is_finite() {
            return Err(ShaderError::NonFiniteValue);
        }
        self.resource_mut(id)?.uniforms[slot][0] = value;
        Ok(())
    }
    pub fn set_vector(&mut self, id: i64, slot: i64, value: [f32; 2]) -> Result<(), ShaderError> {
        let slot = checked_slot(slot)?;
        if !value.into_iter().all(f32::is_finite) {
            return Err(ShaderError::NonFiniteValue);
        }
        self.resource_mut(id)?.uniforms[slot][0..2].copy_from_slice(&value);
        Ok(())
    }
    pub fn set_color(&mut self, id: i64, slot: i64, value: [f32; 4]) -> Result<(), ShaderError> {
        let slot = checked_slot(slot)?;
        if !value.into_iter().all(f32::is_finite) {
            return Err(ShaderError::NonFiniteValue);
        }
        self.resource_mut(id)?.uniforms[slot] = value;
        Ok(())
    }
    pub fn set_texture(&mut self, id: i64, texture: TextureResource) -> Result<(), ShaderError> {
        self.resource_mut(id)?.texture = Some(texture);
        Ok(())
    }
    pub fn clear_texture(&mut self, id: i64) -> Result<(), ShaderError> {
        self.resource_mut(id)?.texture = None;
        Ok(())
    }
    pub fn is_valid(&self, id: i64) -> bool {
        self.items.get(id).is_some()
    }
    pub(crate) fn live_ids(&self) -> std::collections::HashSet<i64> {
        self.items.live_ids().into_iter().collect()
    }
}

fn checked_slot(slot: i64) -> Result<usize, ShaderError> {
    if slot < 0 || slot as usize >= UNIFORM_SLOTS {
        Err(ShaderError::InvalidSlot)
    } else {
        Ok(slot as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VALID: &str = "@fragment fn fs_main(input: A2DVertexOutput) -> @location(0) vec4<f32> { return textureSample(texture0, sampler0, input.uv) * input.color * a2d.values[0]; }";
    #[test]
    fn validates_wgsl_and_rejects_invalid_source() {
        let mut store = ShaderStore::default();
        assert!(
            store
                .create("@fragment fn nope( ->".into())
                .unwrap_err()
                .contains("WGSL parse failed")
        );
        assert!(
            store
                .create("@compute @workgroup_size(1) fn compute_main() {}".into())
                .unwrap_err()
                .contains("fragment entry point named fs_main")
        );
        assert!(store.create(VALID.into()).is_ok());
    }
    #[test]
    fn uniforms_are_bounded_finite_and_handles_are_generational() {
        let mut store = ShaderStore::default();
        let id = store.create(VALID.into()).unwrap();
        store.set_float(id, 0, 0.75).unwrap();
        store.set_vector(id, 1, [2.0, 3.0]).unwrap();
        store.set_color(id, 2, [1.0, 0.5, 0.25, 1.0]).unwrap();
        assert_eq!(store.snapshot(id).unwrap().uniforms[1][..2], [2.0, 3.0]);
        assert_eq!(store.set_float(id, 16, 1.0), Err(ShaderError::InvalidSlot));
        assert_eq!(
            store.set_float(id, 0, f32::NAN),
            Err(ShaderError::NonFiniteValue)
        );
        store.destroy(id).unwrap();
        assert_eq!(store.snapshot(id).unwrap_err(), ShaderError::InvalidHandle);
    }
}
