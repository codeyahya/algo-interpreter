use crate::Color;
use crate::camera::Camera2D;
use crate::geometry::{BlendMode, ScissorRect, Vertex};
use crate::images::{Filter, Resources, TextureData, TextureResource, Wrap};
use crate::input::{Cursor, SharedInput, key_id, mouse_id};
use algo::{
    Diagnostic, NativeContext,
    interpreter::Value,
    types::{DeclaredType, SimpleType},
};
use std::sync::Arc;
use thiserror::Error;
use wgpu::util::DeviceExt;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, Ime, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

#[derive(Debug, Clone)]
pub struct DrawBatch {
    pub start: u32,
    pub end: u32,
    pub blend: BlendMode,
    pub scissor: Option<ScissorRect>,
    pub texture: Option<Arc<TextureData>>,
    pub filter: Filter,
    pub wrap: Wrap,
    pub target: Option<crate::images::RenderTextureResource>,
    pub shader: Option<crate::shaders::ShaderSnapshot>,
    pub post_process_capture: bool,
    pub lighting: Option<crate::lighting::LightingSnapshot>,
    pub texture_lighting: Option<crate::lighting::TextureLightingSnapshot>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingMode {
    Lit,
    Unlit,
}
#[derive(Debug, Clone)]
pub struct PostProcessBoundary {
    pub batch_index: usize,
    pub effects: Vec<crate::post_processing::EffectSnapshot>,
}
impl DrawBatch {
    fn same_state(
        &self,
        blend: BlendMode,
        scissor: Option<ScissorRect>,
        texture: Option<&TextureResource>,
    ) -> bool {
        if self.blend != blend || self.scissor != scissor {
            return false;
        }
        match (&self.texture, texture) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.identity == b.data.identity && self.filter == b.filter && self.wrap == b.wrap
            }
            _ => false,
        }
    }
}
fn same_shader_state(
    a: Option<&crate::shaders::ShaderSnapshot>,
    b: Option<&crate::shaders::ShaderSnapshot>,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.id == b.id
                && a.uniforms == b.uniforms
                && a.texture
                    .as_ref()
                    .map(|t| (t.data.identity, t.filter, t.wrap))
                    == b.texture
                        .as_ref()
                        .map(|t| (t.data.identity, t.filter, t.wrap))
        }
        _ => false,
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneGeometryError {
    VertexLimit,
    NonFiniteTransform,
    ActiveRenderTargetSample,
}
#[derive(Debug, Clone)]
pub struct Scene {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub drawable_width: u32,
    pub drawable_height: u32,
    pub dpi_scale: f64,
    pub background: Color,
    pub vertices: Vec<Vertex>,
    pub batches: Vec<DrawBatch>,
    pub blend: BlendMode,
    pub line_width: f32,
    pub scissor: Option<ScissorRect>,
    pub(crate) scissor_stack: Vec<Option<ScissorRect>>,
    pub camera: Option<Camera2D>,
    pub(crate) camera_stack: Vec<Option<Camera2D>>,
    pub active_texture: Option<TextureResource>,
    pub active_render_target: Option<crate::images::RenderTextureResource>,
    pub render_target_stack: Vec<Option<crate::images::RenderTextureResource>>,
    pub active_shader: Option<crate::shaders::ShaderSnapshot>,
    pub shader_stack: Vec<Option<crate::shaders::ShaderSnapshot>>,
    pub post_process_capture: bool,
    pub post_process_boundaries: Vec<PostProcessBoundary>,
    pub lighting_mode: LightingMode,
    pub lighting_mode_stack: Vec<LightingMode>,
    pub lighting_layer: u8,
    pub resources: std::rc::Rc<std::cell::RefCell<Resources>>,
}
impl Scene {
    pub fn clear_frame(&mut self) {
        self.vertices.clear();
        self.batches.clear();
        self.blend = BlendMode::Alpha;
        self.line_width = 1.;
        self.scissor = None;
        self.scissor_stack.clear();
        self.camera = None;
        self.camera_stack.clear();
        self.active_texture = None;
        self.active_render_target = None;
        self.render_target_stack.clear();
        self.active_shader = None;
        self.shader_stack.clear();
        self.post_process_capture = false;
        self.post_process_boundaries.clear();
        self.lighting_mode = LightingMode::Lit;
        self.lighting_mode_stack.clear();
        self.lighting_layer = 0;
    }
    pub fn push_geometry(&mut self, mut vertices: Vec<Vertex>) -> Result<(), SceneGeometryError> {
        if vertices.is_empty() {
            return Ok(());
        }
        if self.active_render_target.as_ref().is_some_and(|target| {
            self.active_texture
                .as_ref()
                .is_some_and(|texture| texture.data.identity == target.texture.data.identity)
                || self
                    .active_shader
                    .as_ref()
                    .and_then(|shader| shader.texture.as_ref())
                    .is_some_and(|texture| texture.data.identity == target.texture.data.identity)
        }) {
            return Err(SceneGeometryError::ActiveRenderTargetSample);
        }
        if self.vertices.len().saturating_add(vertices.len()) > crate::geometry::MAX_VERTICES {
            return Err(SceneGeometryError::VertexLimit);
        }
        if let Some(camera) = self.camera {
            for vertex in &mut vertices {
                vertex.position = camera
                    .world_to_screen(vertex.position)
                    .ok_or(SceneGeometryError::NonFiniteTransform)?;
            }
        }
        let start = self.vertices.len() as u32;
        let lighting = self.current_lighting_snapshot();
        let texture_lighting = self.current_texture_lighting_snapshot(&vertices);
        self.vertices.extend(vertices);
        let end = self.vertices.len() as u32;
        if let Some(last) = self.batches.last_mut() {
            if last.end == start
                && last.same_state(self.blend, self.scissor, self.active_texture.as_ref())
                && last.target.as_ref().map(|t| t.texture.data.identity)
                    == self
                        .active_render_target
                        .as_ref()
                        .map(|t| t.texture.data.identity)
                && same_shader_state(last.shader.as_ref(), self.active_shader.as_ref())
                && last.post_process_capture == self.post_process_capture
                && last.lighting == lighting
                && last.texture_lighting == texture_lighting
            {
                last.end = end;
                return Ok(());
            }
        }
        self.batches.push(DrawBatch {
            start,
            end,
            blend: self.blend,
            scissor: self.scissor,
            texture: self.active_texture.as_ref().map(|t| t.data.clone()),
            filter: self
                .active_texture
                .as_ref()
                .map_or(Filter::Linear, |t| t.filter),
            wrap: self.active_texture.as_ref().map_or(Wrap::Clamp, |t| t.wrap),
            target: self.active_render_target.clone(),
            shader: self.active_shader.clone(),
            post_process_capture: self.post_process_capture,
            lighting,
            texture_lighting,
        });
        Ok(())
    }
    pub fn push_geometry_buffer(
        &mut self,
        vertices: &mut Vec<Vertex>,
    ) -> Result<(), SceneGeometryError> {
        if vertices.is_empty() {
            return Ok(());
        }
        if self.active_render_target.as_ref().is_some_and(|target| {
            self.active_texture
                .as_ref()
                .is_some_and(|texture| texture.data.identity == target.texture.data.identity)
                || self
                    .active_shader
                    .as_ref()
                    .and_then(|shader| shader.texture.as_ref())
                    .is_some_and(|texture| texture.data.identity == target.texture.data.identity)
        }) {
            return Err(SceneGeometryError::ActiveRenderTargetSample);
        }
        if self.vertices.len().saturating_add(vertices.len()) > crate::geometry::MAX_VERTICES {
            return Err(SceneGeometryError::VertexLimit);
        }
        if let Some(camera) = self.camera {
            for vertex in vertices.iter_mut() {
                vertex.position = camera
                    .world_to_screen(vertex.position)
                    .ok_or(SceneGeometryError::NonFiniteTransform)?;
            }
        }
        let start = self.vertices.len() as u32;
        let lighting = self.current_lighting_snapshot();
        let texture_lighting = self.current_texture_lighting_snapshot(vertices);
        self.vertices.extend_from_slice(vertices);
        let end = self.vertices.len() as u32;
        vertices.clear();
        if let Some(last) = self.batches.last_mut() {
            if last.end == start
                && last.same_state(self.blend, self.scissor, self.active_texture.as_ref())
                && last.target.as_ref().map(|t| t.texture.data.identity)
                    == self
                        .active_render_target
                        .as_ref()
                        .map(|t| t.texture.data.identity)
                && same_shader_state(last.shader.as_ref(), self.active_shader.as_ref())
                && last.post_process_capture == self.post_process_capture
                && last.lighting == lighting
                && last.texture_lighting == texture_lighting
            {
                last.end = end;
                return Ok(());
            }
        }
        self.batches.push(DrawBatch {
            start,
            end,
            blend: self.blend,
            scissor: self.scissor,
            texture: self.active_texture.as_ref().map(|t| t.data.clone()),
            filter: self
                .active_texture
                .as_ref()
                .map_or(Filter::Linear, |t| t.filter),
            wrap: self.active_texture.as_ref().map_or(Wrap::Clamp, |t| t.wrap),
            target: self.active_render_target.clone(),
            shader: self.active_shader.clone(),
            post_process_capture: self.post_process_capture,
            lighting,
            texture_lighting,
        });
        Ok(())
    }
    pub fn begin_scissor(&mut self, rect: ScissorRect) {
        self.scissor_stack.push(self.scissor);
        self.scissor = Some(self.scissor.map_or(rect, |current| current.intersect(rect)));
    }
    pub fn end_scissor(&mut self) {
        if let Some(previous) = self.scissor_stack.pop() {
            self.scissor = previous
        } else {
            tracing::warn!("EndScissorMode called without a matching BeginScissorMode");
            self.scissor = None;
        }
    }
    pub fn begin_camera(&mut self, camera: Camera2D) {
        self.camera_stack.push(self.camera);
        self.camera = Some(camera);
    }
    pub fn begin_texture_mode(
        &mut self,
        target: crate::images::RenderTextureResource,
    ) -> Result<(), ()> {
        if !self.render_target_stack.is_empty() {
            return Err(());
        }
        self.render_target_stack
            .push(self.active_render_target.clone());
        self.active_render_target = Some(target);
        Ok(())
    }
    pub fn end_texture_mode(&mut self) -> bool {
        if let Some(previous) = self.render_target_stack.pop() {
            self.active_render_target = previous;
            true
        } else {
            tracing::warn!("EndTextureMode called without a matching BeginTextureMode");
            false
        }
    }
    pub fn begin_shader_mode(&mut self, shader: crate::shaders::ShaderSnapshot) {
        self.shader_stack.push(self.active_shader.clone());
        self.active_shader = Some(shader);
    }
    pub fn end_shader_mode(&mut self) -> bool {
        if let Some(previous) = self.shader_stack.pop() {
            self.active_shader = previous;
            true
        } else {
            tracing::warn!("EndShaderMode called without a matching BeginShaderMode");
            false
        }
    }
    pub fn begin_post_processing(&mut self) {
        if self.post_process_capture {
            tracing::warn!(
                "BeginPostProcessing called while a post-processing scene is already active"
            );
            return;
        }
        self.post_process_capture = true;
    }
    fn current_lighting_snapshot(&self) -> Option<crate::lighting::LightingSnapshot> {
        if self.lighting_mode == LightingMode::Unlit || self.active_shader.is_some() {
            return None;
        }
        let (width, height) = self
            .active_render_target
            .as_ref()
            .map_or((self.width as f32, self.height as f32), |target| {
                (target.width as f32, target.height as f32)
            });
        self.resources
            .borrow()
            .lighting
            .snapshot(self.camera, [width, height], self.lighting_layer)
    }
    fn current_texture_lighting_snapshot(
        &self,
        vertices: &[Vertex],
    ) -> Option<crate::lighting::TextureLightingSnapshot> {
        if self.lighting_mode == LightingMode::Unlit || self.active_shader.is_some() {
            return None;
        }
        let texture = self.active_texture.as_ref()?;
        let fallback_rotation = self.camera.map_or(0.0, |c| c.rotation.to_radians());
        let normal_rotation = vertices
            .first()
            .zip(vertices.get(1))
            .and_then(|(a, b)| {
                let du = b.uv[0] - a.uv[0];
                let dv = b.uv[1] - a.uv[1];
                let px = b.position[0] - a.position[0];
                let py = b.position[1] - a.position[1];
                ((du * du + dv * dv) > 1e-10 && px.hypot(py) > 1e-5)
                    .then_some(py.atan2(px) - dv.atan2(du))
            })
            .unwrap_or(fallback_rotation);
        let normal_map =
            texture.normal_map.and_then(|id| {
                self.resources.borrow().texture(id).ok().map(|map| {
                    crate::lighting::NormalMapSnapshot {
                        data: map.data.clone(),
                        filter: map.filter,
                        wrap: map.wrap,
                    }
                })
            });
        Some(crate::lighting::TextureLightingSnapshot {
            normal_map,
            emission: texture.emission,
            ambient_factor: texture.ambient_factor,
            lighting_enabled: texture.lighting_enabled,
            normal_rotation,
        })
    }
    pub fn set_lighting_mode(&mut self, mode: LightingMode) {
        self.lighting_mode = mode;
    }
    pub fn begin_unlit(&mut self) {
        self.lighting_mode_stack.push(self.lighting_mode);
        self.lighting_mode = LightingMode::Unlit;
    }
    pub fn end_lighting_mode(&mut self) -> bool {
        if let Some(mode) = self.lighting_mode_stack.pop() {
            self.lighting_mode = mode;
            true
        } else {
            tracing::warn!("EndLightingMode called without matching BeginUnlitMode");
            false
        }
    }
    pub fn apply_post_processing(&mut self, effects: Vec<crate::post_processing::EffectSnapshot>) {
        if !self.post_process_capture {
            tracing::warn!("ApplyPostProcessing called without BeginPostProcessing");
            return;
        }
        self.post_process_capture = false;
        if !self.batches.is_empty() {
            self.post_process_boundaries.push(PostProcessBoundary {
                batch_index: self.batches.len(),
                effects,
            });
        }
    }
    pub fn end_camera(&mut self) -> bool {
        if let Some(previous) = self.camera_stack.pop() {
            self.camera = previous;
            true
        } else {
            tracing::warn!("EndCamera2D called without a matching BeginCamera2D");
            self.camera = None;
            false
        }
    }
    pub fn finish_draw(&mut self) {
        if !self.lighting_mode_stack.is_empty() {
            tracing::warn!(
                depth = self.lighting_mode_stack.len(),
                "Unclosed unlit scopes restored at end of Draw"
            );
            self.lighting_mode_stack.clear();
        }
        self.lighting_mode = LightingMode::Lit;
        if self.post_process_capture {
            tracing::warn!("Unclosed post-processing scope was applied at end of Draw");
            let effects = self.resources.borrow().post_processing.snapshots();
            self.apply_post_processing(effects);
        }
        if !self.camera_stack.is_empty() {
            tracing::warn!(
                depth = self.camera_stack.len(),
                "Unclosed Camera2D scopes were restored at end of Draw"
            );
            self.camera_stack.clear();
        }
        self.camera = None;
        if !self.render_target_stack.is_empty() {
            tracing::warn!(
                depth = self.render_target_stack.len(),
                "Unclosed texture mode scopes were restored at end of Draw"
            );
            self.render_target_stack.clear();
            self.active_render_target = None;
        }
        if !self.shader_stack.is_empty() {
            tracing::warn!(
                depth = self.shader_stack.len(),
                "Unclosed shader scopes were restored at end of Draw"
            );
            self.shader_stack.clear();
            self.active_shader = None;
        }
    }
}
pub type SharedScene = std::rc::Rc<std::cell::RefCell<Scene>>;
#[derive(Debug, Error)]
pub enum AppError {
    #[error("window event loop failed: {0}")]
    EventLoop(String),
    #[error("GPU initialization failed: {0}")]
    Gpu(String),
}

/// Run callbacks on the winit event-loop thread. Algo execution remains synchronous and confined
/// to that thread for the entire application lifetime.
pub fn run_callbacks(
    scene: SharedScene,
    input: SharedInput,
    context: &mut NativeContext<'_>,
) -> Result<(), Diagnostic> {
    let span = algo::lexer::Span::new(0, 0);
    context.validate_procedure_callback("Init", &[], span)?;
    context.validate_procedure_callback(
        "Update",
        &[DeclaredType::Simple(SimpleType::Real)],
        span,
    )?;
    context.validate_procedure_callback("Draw", &[], span)?;
    let event_loop =
        EventLoop::new().map_err(|e| Diagnostic::runtime(format!("A2D event loop: {e}"), span))?;
    let mut app = App {
        scene: scene.clone(),
        input,
        window: None,
        gpu: None,
        error: None,
        context: Some(context),
        last_frame: std::time::Instant::now(),
        next_frame: std::time::Instant::now(),
        initialized: false,
    };
    let event_result = event_loop
        .run_app(&mut app)
        .map_err(|e| Diagnostic::runtime(format!("A2D event loop: {e}"), span));
    let cleanup_result = if let Some(context) = app.context.as_deref_mut() {
        crate::game_registration::shutdown_game_runtime(&scene, context, span)
    } else {
        Ok(())
    };
    if let Some(e) = app.error {
        return Err(Diagnostic::runtime(e, span));
    }
    event_result?;
    cleanup_result
}
struct App<'a, 'b> {
    scene: SharedScene,
    input: SharedInput,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    error: Option<String>,
    context: Option<&'a mut NativeContext<'b>>,
    last_frame: std::time::Instant,
    next_frame: std::time::Instant,
    initialized: bool,
}
fn sync_scene_viewport(
    scene: &SharedScene,
    drawable_width: u32,
    drawable_height: u32,
    dpi_scale: f64,
) {
    let Some((logical_width, logical_height)) =
        logical_viewport_size(drawable_width, drawable_height, dpi_scale)
    else {
        return;
    };
    let mut scene = scene.borrow_mut();
    scene.drawable_width = drawable_width;
    scene.drawable_height = drawable_height;
    scene.dpi_scale = dpi_scale;
    scene.width = logical_width;
    scene.height = logical_height;
}
fn logical_viewport_size(
    drawable_width: u32,
    drawable_height: u32,
    dpi_scale: f64,
) -> Option<(u32, u32)> {
    if drawable_width == 0 || drawable_height == 0 || !dpi_scale.is_finite() || dpi_scale <= 0.0 {
        return None;
    }
    Some((
        (drawable_width as f64 / dpi_scale).round().max(1.0) as u32,
        (drawable_height as f64 / dpi_scale).round().max(1.0) as u32,
    ))
}
impl ApplicationHandler for App<'_, '_> {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let scene = self.scene.borrow();
        let attrs = Window::default_attributes()
            .with_title(&scene.title)
            .with_inner_size(winit::dpi::LogicalSize::new(scene.width, scene.height));
        drop(scene);
        match el.create_window(attrs) {
            Ok(w) => {
                let w = Arc::new(w);
                let size = w.inner_size();
                sync_scene_viewport(&self.scene, size.width, size.height, w.scale_factor());
                // Receive composed Unicode text through `Ime::Commit`; physical key
                // events continue to drive the key-state API outside IME preedit.
                w.set_ime_allowed(true);
                match pollster::block_on(Gpu::new(w.clone())) {
                    Ok(g) => {
                        self.window = Some(w);
                        self.gpu = Some(g);
                        if let Some(window) = &self.window {
                            if let Some(context) = self.context.as_deref_mut() {
                                if let Err(e) = context.invoke_procedure_callback(
                                    "Init",
                                    &[],
                                    algo::lexer::Span::new(0, 0),
                                ) {
                                    self.error = Some(e.to_string());
                                    el.exit();
                                    return;
                                }
                            }
                            self.initialized = true;
                            window.request_redraw();
                        }
                    }
                    Err(e) => {
                        tracing::error!(error=%e,"A2D GPU initialization failed");
                        self.error = Some(e.to_string());
                        el.exit();
                    }
                }
            }
            Err(e) => {
                tracing::error!(error=%e,"A2D window creation failed");
                self.error = Some(e.to_string());
                el.exit();
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_none_or(|w| w.id() != id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                let dpi_scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
                sync_scene_viewport(&self.scene, size.width, size.height, dpi_scale);
                if let Some(g) = &mut self.gpu {
                    g.resize(size.width, size.height)
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let dpi_scale = window.scale_factor();
                    sync_scene_viewport(&self.scene, size.width, size.height, dpi_scale);
                    if let Some(g) = &mut self.gpu {
                        g.resize(size.width, size.height)
                    }
                }
            }
            WindowEvent::Focused(false) => self.input.borrow_mut().focus_lost(),
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(id) = key_id(event.physical_key) {
                    self.input
                        .borrow_mut()
                        .key_event(id, event.state, event.repeat)
                }
                if event.state == ElementState::Pressed {
                    if let Some(text) = event.text {
                        self.input.borrow_mut().text(text.as_str())
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => self.input.borrow_mut().text(&text),
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
                self.input
                    .borrow_mut()
                    .cursor_moved(position.x / scale, position.y / scale)
            }
            WindowEvent::CursorEntered { .. } => self.input.borrow_mut().cursor_entered(true),
            WindowEvent::CursorLeft { .. } => self.input.borrow_mut().cursor_entered(false),
            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(id) = mouse_id(button) {
                    self.input.borrow_mut().mouse_button(id, state)
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
                self.input.borrow_mut().wheel_event(delta, scale)
            }
            WindowEvent::RedrawRequested => {
                if let Some(g) = &mut self.gpu {
                    let now = std::time::Instant::now();
                    let dt = now
                        .duration_since(self.last_frame)
                        .as_secs_f64()
                        .clamp(0.0, 1.0);
                    self.last_frame = now;
                    if self.initialized {
                        if let Some(context) = self.context.as_deref_mut() {
                            if let Err(e) = crate::game_registration::begin_game_frame(
                                &self.scene,
                                dt,
                                algo::lexer::Span::new(0, 0),
                            ) {
                                self.error = Some(e.to_string());
                                el.exit();
                                return;
                            }
                            if let Err(e) = context.invoke_procedure_callback(
                                "Update",
                                &[Value::Real(dt)],
                                algo::lexer::Span::new(0, 0),
                            ) {
                                tracing::error!(error=%e,"Algo Update callback failed");
                                self.error = Some(e.to_string());
                                el.exit();
                                return;
                            }
                            let dt = match crate::game_registration::update_game_runtime(
                                &self.scene,
                                context,
                                dt,
                                algo::lexer::Span::new(0, 0),
                            ) {
                                Ok(dt) => dt as f32,
                                Err(e) => {
                                    tracing::error!(error=%e,"A2D game runtime update failed");
                                    self.error = Some(e.to_string());
                                    el.exit();
                                    return;
                                }
                            };
                            self.scene
                                .borrow()
                                .resources
                                .borrow_mut()
                                .physics
                                .advance_frame(dt);
                            {
                                let scene = self.scene.borrow();
                                let mut resources = scene.resources.borrow_mut();
                                resources.animations.advance_frame(dt);
                                resources.particles.advance_frame(dt);
                                resources.tilemaps.advance_animations(dt);
                            }
                            self.scene.borrow_mut().clear_frame();
                            if let Err(e) = crate::game_registration::draw_game_runtime(
                                &self.scene,
                                context,
                                algo::lexer::Span::new(0, 0),
                            ) {
                                tracing::error!(error=%e,"A2D game runtime draw failed");
                                self.error = Some(e.to_string());
                                el.exit();
                                return;
                            }
                            let draw_result = context.invoke_procedure_callback(
                                "Draw",
                                &[],
                                algo::lexer::Span::new(0, 0),
                            );
                            let debug_geometry = self
                                .scene
                                .borrow()
                                .resources
                                .borrow()
                                .physics
                                .debug_geometry();
                            if !debug_geometry.is_empty() {
                                if let Err(e) =
                                    self.scene.borrow_mut().push_geometry(debug_geometry)
                                {
                                    tracing::warn!(error=?e,"A2D physics debug draw exceeded scene limits");
                                }
                            }
                            self.scene.borrow_mut().finish_draw();
                            if let Err(e) = draw_result {
                                tracing::error!(error=%e,"Algo Draw callback failed");
                                self.error = Some(e.to_string());
                                el.exit();
                                return;
                            }
                        }
                    }
                    if let Some(w) = &self.window {
                        apply_cursor(w, &self.input);
                    }
                    let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
                    if let Err(e) = g.render(&self.scene.borrow(), scale) {
                        self.error = Some(e.to_string());
                        el.exit()
                    } else {
                        self.input.borrow_mut().end_frame();
                        self.next_frame =
                            std::time::Instant::now() + std::time::Duration::from_millis(16);
                    }
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = std::time::Instant::now();
        if now >= self.next_frame {
            if let Some(w) = &self.window {
                w.request_redraw()
            }
            self.next_frame = now + std::time::Duration::from_millis(16);
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}
fn apply_cursor(window: &Window, input: &SharedInput) {
    let mut state = input.borrow_mut();
    window.set_cursor(match state.cursor() {
        Cursor::Default => winit::window::CursorIcon::Default,
        Cursor::Pointer => winit::window::CursorIcon::Pointer,
        Cursor::Text => winit::window::CursorIcon::Text,
        Cursor::Crosshair => winit::window::CursorIcon::Crosshair,
        Cursor::Grab => winit::window::CursorIcon::Grab,
        Cursor::ResizeHorizontal => winit::window::CursorIcon::EwResize,
        Cursor::ResizeVertical => winit::window::CursorIcon::NsResize,
    });
    window.set_cursor_visible(!state.is_cursor_hidden());
    if let Some((x, y)) = state.take_pending_position() {
        let scale = window.scale_factor();
        if let Err(e) =
            window.set_cursor_position(winit::dpi::PhysicalPosition::new(x * scale, y * scale))
        {
            tracing::warn!(error=%e,"Could not set A2D cursor position")
        }
    }
}

#[cfg(test)]
mod render_state_tests {
    use super::*;
    #[test]
    fn batches_keep_order_and_snapshot_blend_and_scissor_state() {
        let mut scene = Scene {
            title: String::new(),
            width: 100,
            height: 100,
            drawable_width: 100,
            drawable_height: 100,
            dpi_scale: 1.0,
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
            active_texture: None,
            active_render_target: None,
            render_target_stack: Vec::new(),
            active_shader: None,
            shader_stack: Vec::new(),
            post_process_capture: false,
            post_process_boundaries: Vec::new(),
            lighting_mode: LightingMode::Lit,
            lighting_mode_stack: Vec::new(),
            lighting_layer: 0,
            resources: std::rc::Rc::new(std::cell::RefCell::new(Resources::default())),
        };
        let v = crate::geometry::rectangle(0., 0., 1., 1., Color::WHITE).unwrap();
        scene.push_geometry(v.clone()).unwrap();
        scene.blend = BlendMode::Additive;
        scene.begin_scissor(ScissorRect {
            x: 1.,
            y: 2.,
            width: 5.,
            height: 6.,
        });
        scene.begin_scissor(ScissorRect {
            x: 3.,
            y: 4.,
            width: 2.,
            height: 2.,
        });
        scene.push_geometry(v.clone()).unwrap();
        scene.end_scissor();
        assert_eq!(
            scene.scissor,
            Some(ScissorRect {
                x: 1.,
                y: 2.,
                width: 5.,
                height: 6.
            })
        );
        scene.end_scissor();
        scene.push_geometry(v).unwrap();
        assert_eq!(scene.batches.len(), 3);
        assert_eq!(scene.batches[0].blend, BlendMode::Alpha);
        assert_eq!(scene.batches[1].blend, BlendMode::Additive);
        assert_eq!(
            scene.batches[1].scissor,
            Some(ScissorRect {
                x: 3.,
                y: 4.,
                width: 2.,
                height: 2.
            })
        );
        assert_eq!(scene.batches[2].scissor, None);
        assert_eq!(scene.vertices.len(), 18);
        scene.begin_post_processing();
        scene
            .push_geometry(crate::geometry::rectangle(0., 0., 2., 2., Color::WHITE).unwrap())
            .unwrap();
        scene.apply_post_processing(Vec::new());
        scene
            .push_geometry(crate::geometry::rectangle(0., 0., 2., 2., Color::WHITE).unwrap())
            .unwrap();
        assert_eq!(scene.post_process_boundaries[0].batch_index, 4);
        assert!(scene.batches[3].post_process_capture);
        assert!(!scene.batches[4].post_process_capture);
        scene.resources.borrow_mut().lighting.initialize();
        scene
            .resources
            .borrow_mut()
            .lighting
            .create_light([20., 20.], [1., 0.5, 0.2, 1.], 1., 40.)
            .unwrap();
        scene
            .push_geometry(crate::geometry::rectangle(0., 0., 3., 3., Color::WHITE).unwrap())
            .unwrap();
        assert!(scene.batches.last().unwrap().lighting.is_some());
        scene.begin_unlit();
        scene
            .push_geometry(crate::geometry::rectangle(4., 0., 3., 3., Color::WHITE).unwrap())
            .unwrap();
        assert!(scene.batches.last().unwrap().lighting.is_none());
        assert!(scene.end_lighting_mode());
        scene
            .push_geometry(crate::geometry::rectangle(8., 0., 3., 3., Color::WHITE).unwrap())
            .unwrap();
        assert!(scene.batches.last().unwrap().lighting.is_some());
    }
    #[test]
    fn nested_camera_scopes_restore_and_unclosed_or_unmatched_scopes_are_safe() {
        let mut scene = Scene {
            title: String::new(),
            width: 100,
            height: 100,
            drawable_width: 100,
            drawable_height: 100,
            dpi_scale: 1.0,
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
            active_texture: None,
            active_render_target: None,
            render_target_stack: Vec::new(),
            active_shader: None,
            shader_stack: Vec::new(),
            post_process_capture: false,
            post_process_boundaries: Vec::new(),
            lighting_mode: LightingMode::Lit,
            lighting_mode_stack: Vec::new(),
            lighting_layer: 0,
            resources: std::rc::Rc::new(std::cell::RefCell::new(Resources::default())),
        };
        let first = Camera2D::new([0., 0.], [10., 20.], 0., 1.).unwrap();
        let second = Camera2D::new([0., 0.], [30., 40.], 0., 1.).unwrap();
        let rect = crate::geometry::rectangle(0., 0., 2., 2., Color::WHITE).unwrap();
        scene.begin_camera(first);
        scene.push_geometry(rect.clone()).unwrap();
        scene.begin_camera(second);
        scene.begin_scissor(ScissorRect {
            x: 1.,
            y: 2.,
            width: 20.,
            height: 30.,
        });
        scene.push_geometry(rect.clone()).unwrap();
        scene.end_scissor();
        scene.end_camera();
        scene.push_geometry(rect.clone()).unwrap();
        scene.end_camera();
        scene.push_geometry(rect).unwrap();
        assert_eq!(scene.vertices[0].position, [10., 20.]);
        assert_eq!(scene.vertices[6].position, [30., 40.]);
        assert_eq!(scene.vertices[12].position, [10., 20.]);
        assert_eq!(scene.vertices[18].position, [0., 0.]);
        assert_eq!(
            scene.batches[1].scissor,
            Some(ScissorRect {
                x: 1.,
                y: 2.,
                width: 20.,
                height: 30.
            })
        );
        assert!(!scene.end_camera());
        scene.begin_camera(first);
        scene.finish_draw();
        assert!(scene.camera.is_none());
        assert!(scene.camera_stack.is_empty());
    }
    #[test]
    fn texture_state_batches_in_order_and_uses_camera_transform() {
        let mut scene = Scene {
            title: String::new(),
            width: 100,
            height: 100,
            drawable_width: 100,
            drawable_height: 100,
            dpi_scale: 1.0,
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
            active_texture: None,
            active_render_target: None,
            render_target_stack: Vec::new(),
            active_shader: None,
            shader_stack: Vec::new(),
            post_process_capture: false,
            post_process_boundaries: Vec::new(),
            lighting_mode: LightingMode::Lit,
            lighting_mode_stack: Vec::new(),
            lighting_layer: 0,
            resources: std::rc::Rc::new(std::cell::RefCell::new(Resources::default())),
        };
        let image = scene
            .resources
            .borrow_mut()
            .create_image(2, 2, Color::WHITE)
            .unwrap();
        let t1 = scene.resources.borrow_mut().create_texture(image).unwrap();
        let t2 = scene.resources.borrow_mut().create_texture(image).unwrap();
        let one = scene.resources.borrow().texture(t1).unwrap().clone();
        let two = scene.resources.borrow().texture(t2).unwrap().clone();
        let rect = crate::geometry::rectangle(0., 0., 2., 2., Color::WHITE).unwrap();
        scene.active_texture = Some(one.clone());
        scene.push_geometry(rect.clone()).unwrap();
        scene.push_geometry(rect.clone()).unwrap();
        scene.active_texture = Some(two);
        scene.push_geometry(rect.clone()).unwrap();
        let camera = Camera2D::new([0., 0.], [5., 6.], 0., 1.).unwrap();
        scene.begin_camera(camera);
        scene.active_texture = Some(one);
        scene.push_geometry(rect).unwrap();
        assert_eq!(scene.batches.len(), 3);
        assert_eq!(scene.batches[0].start, 0);
        assert_eq!(scene.batches[0].end, 12);
        assert_ne!(
            scene.batches[0].texture.as_ref().unwrap().identity,
            scene.batches[1].texture.as_ref().unwrap().identity
        );
        assert_eq!(scene.vertices[18].position, [5., 6.]);
    }

    #[test]
    fn texture_mode_rejects_nesting_and_restores_the_previous_target() {
        let mut scene = Scene {
            title: String::new(),
            width: 64,
            height: 64,
            drawable_width: 64,
            drawable_height: 64,
            dpi_scale: 1.0,
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.0,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
            active_texture: None,
            active_render_target: None,
            render_target_stack: Vec::new(),
            active_shader: None,
            shader_stack: Vec::new(),
            post_process_capture: false,
            post_process_boundaries: Vec::new(),
            lighting_mode: LightingMode::Lit,
            lighting_mode_stack: Vec::new(),
            lighting_layer: 0,
            resources: std::rc::Rc::new(std::cell::RefCell::new(Resources::default())),
        };
        let first = scene
            .resources
            .borrow_mut()
            .create_render_texture(20, 10)
            .unwrap();
        let second = scene
            .resources
            .borrow_mut()
            .create_render_texture(10, 10)
            .unwrap();
        let a = scene
            .resources
            .borrow()
            .render_texture(first)
            .unwrap()
            .clone();
        let b = scene
            .resources
            .borrow()
            .render_texture(second)
            .unwrap()
            .clone();
        scene.begin_texture_mode(a.clone()).unwrap();
        assert!(scene.begin_texture_mode(b).is_err());
        assert!(scene.end_texture_mode());
        assert!(scene.active_render_target.is_none());
        assert!(!scene.end_texture_mode());
    }
}
struct Gpu {
    _instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    alpha_pipeline: wgpu::RenderPipeline,
    additive_pipeline: wgpu::RenderPipeline,
    opaque_pipeline: wgpu::RenderPipeline,
    vertex_buffer: Option<wgpu::Buffer>,
    vertex_capacity: u64,
    staging: Vec<Vertex>,
    texture_layout: wgpu::BindGroupLayout,
    textures: std::collections::HashMap<(u64, Filter, Wrap), GpuTexture>,
    render_textures: std::collections::HashMap<u64, GpuRenderTexture>,
    shader_layout: wgpu::BindGroupLayout,
    shader_pipelines: std::collections::HashMap<(i64, u8), wgpu::RenderPipeline>,
    lighting_layout: wgpu::BindGroupLayout,
    lighting_pipelines: std::collections::HashMap<u8, wgpu::RenderPipeline>,
    post_pipeline: Option<wgpu::RenderPipeline>,
    post_vertices: Option<wgpu::Buffer>,
    post_scene: Option<GpuRenderTexture>,
    post_scratch: Option<GpuRenderTexture>,
    white: GpuTexture,
}
const POST_TARGET_ID: u64 = u64::MAX;
const POST_SHADER: &str = r#"
@fragment fn fs_main(input: A2DVertexOutput) -> @location(0) vec4<f32> {
 let c = textureSample(texture0, sampler0, input.uv);
 let mode = i32(a2d.values[0].x);
 let p = a2d.values[0].yzw;
 if (mode == 0) { let y = dot(c.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)); return vec4<f32>(vec3<f32>(y), c.a); }
 if (mode == 1) { return vec4<f32>(vec3<f32>(1.0) - c.rgb, c.a); }
 if (mode == 2) { return vec4<f32>(clamp((c.rgb - vec3<f32>(0.5)) * p.y + vec3<f32>(0.5 + p.x), vec3<f32>(0.0), vec3<f32>(1.0)), c.a); }
 if (mode == 3) { let y = dot(c.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)); return vec4<f32>(clamp(vec3<f32>(y) + (c.rgb - vec3<f32>(y)) * p.x, vec3<f32>(0.0), vec3<f32>(1.0)), c.a); }
 if (mode == 4) { let d = vec2<f32>(p.x) / vec2<f32>(textureDimensions(texture0)); let b = textureSample(texture0, sampler0, input.uv); let x = textureSample(texture0, sampler0, input.uv + vec2<f32>(d.x, 0.0)); let y = textureSample(texture0, sampler0, input.uv - vec2<f32>(d.x, 0.0)); let z = textureSample(texture0, sampler0, input.uv + vec2<f32>(0.0, d.y)); let w = textureSample(texture0, sampler0, input.uv - vec2<f32>(0.0, d.y)); return (b * 0.4 + (x + y + z + w) * 0.15); }
 if (mode == 5) { let d = input.uv - vec2<f32>(0.5); let edge = smoothstep(p.y, 0.72, length(d)); return vec4<f32>(c.rgb * (1.0 - edge * p.x), c.a); }
 return c;
}
"#;
struct GpuTexture {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    bind_group: wgpu::BindGroup,
}
struct GpuRenderTexture {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    width: u32,
    height: u32,
}
struct GpuShaderBinding {
    _uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}
struct GpuLightingBinding {
    _uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct LightingUniform {
    values: [[f32; 4]; 60],
}
const LIGHT_SHADER: &str = r#"
struct A2DVertexInput { @location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32> };
struct A2DVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32> };
struct LightUniform { values: array<vec4<f32>, 60>, };
@group(0) @binding(0) var texture0: texture_2d<f32>;
@group(0) @binding(1) var sampler0: sampler;
@group(1) @binding(0) var<uniform> lighting: LightUniform;
@group(2) @binding(0) var normal_texture: texture_2d<f32>;
@group(2) @binding(1) var normal_sampler: sampler;
@vertex fn vs_main(v:A2DVertexInput)->A2DVertexOutput{var o:A2DVertexOutput;o.position=vec4<f32>(v.position,0.0,1.0);o.uv=v.uv;o.color=v.color;return o;}
fn cross2(a:vec2<f32>,b:vec2<f32>)->f32{return a.x*b.y-a.y*b.x;}
fn intersects(a:vec2<f32>,b:vec2<f32>,c:vec2<f32>,d:vec2<f32>)->bool{let r=b-a;let s=d-c;let den=cross2(r,s);if(abs(den)<0.00001){return false;}let t=cross2(c-a,s)/den;let u=cross2(c-a,r)/den;return t>0.002&&t<0.998&&u>0.002&&u<0.998;}
@fragment fn fs_main(input:A2DVertexOutput)->@location(0) vec4<f32>{
 let albedo=textureSample(texture0,sampler0,input.uv)*input.color;
 var normal=vec3<f32>(0.0,0.0,1.0);if(lighting.values[59].x>0.5){normal=normalize(textureSample(normal_texture,normal_sampler,input.uv).rgb*2.0-vec3<f32>(1.0));let c=lighting.values[59].y;let s=lighting.values[59].z;normal=vec3<f32>(normal.x*c-normal.y*s,normal.x*s+normal.y*c,normal.z);}
 let light_scale=lighting.values[58].w;let pixel=input.position.xy;let light_count=i32(lighting.values[1].z);let segment_count=i32(lighting.values[1].w);var illum=lighting.values[0].rgb*light_scale;
 for(var i=0;i<8;i=i+1){if(i>=light_count){break;}let base=2+i*3;let pos_radius=lighting.values[base];let attenuation=lighting.values[base+1].x;let color=lighting.values[base+2];let delta=pos_radius.xy-pixel;let dist=length(delta);let radius=pos_radius.z;if(dist>=radius||radius<=0.0){continue;}var blocked=false;for(var j=0;j<32;j=j+1){if(j>=segment_count){break;}let seg=lighting.values[26+j];if(intersects(pos_radius.xy,pixel,seg.xy,seg.zw)){blocked=true;break;}}if(!blocked){let falloff=pow(max(0.0,1.0-dist/radius),2.0)/(1.0+attenuation*(dist/radius)*(dist/radius));let direction=normalize(vec3<f32>(delta,0.65));let normal_factor=max(0.0,dot(normal,direction));illum=illum+color.rgb*pos_radius.w*falloff*normal_factor;}}
 illum=illum*lighting.values[59].w;return vec4<f32>(albedo.rgb*clamp(illum,vec3<f32>(0.0),vec3<f32>(4.0))+lighting.values[58].rgb*albedo.a,albedo.a);
}
"#;
fn make_gpu_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    width: u32,
    height: u32,
    pixels: &[u8],
    filter: Filter,
    wrap: Wrap,
) -> GpuTexture {
    make_gpu_texture_format(
        device,
        queue,
        layout,
        width,
        height,
        pixels,
        filter,
        wrap,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )
}
fn make_gpu_texture_format(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    width: u32,
    height: u32,
    pixels: &[u8],
    filter: Filter,
    wrap: Wrap,
    format: wgpu::TextureFormat,
) -> GpuTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("A2D RGBA8 texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    let view = texture.create_view(&Default::default());
    let address = match wrap {
        Wrap::Clamp => wgpu::AddressMode::ClampToEdge,
        Wrap::Repeat => wgpu::AddressMode::Repeat,
        Wrap::Mirror => wgpu::AddressMode::MirrorRepeat,
    };
    let mode = match filter {
        Filter::Nearest => wgpu::FilterMode::Nearest,
        Filter::Linear => wgpu::FilterMode::Linear,
    };
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: address,
        address_mode_v: address,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: mode,
        min_filter: mode,
        mipmap_filter: wgpu::FilterMode::Nearest,
        ..Default::default()
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("A2D texture bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    GpuTexture {
        _texture: texture,
        view,
        sampler,
        bind_group,
    }
}
fn make_gpu_render_texture(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
) -> GpuRenderTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("A2D render texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Nearest,
        ..Default::default()
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("A2D render texture bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    GpuRenderTexture {
        _texture: texture,
        view,
        bind_group,
        sampler,
        width,
        height,
    }
}
fn blend_code(blend: BlendMode) -> u8 {
    match blend {
        BlendMode::Alpha => 0,
        BlendMode::Additive => 1,
        BlendMode::Opaque => 2,
    }
}
fn blend_state(blend: BlendMode) -> Option<wgpu::BlendState> {
    match blend {
        BlendMode::Alpha => Some(wgpu::BlendState::ALPHA_BLENDING),
        BlendMode::Additive => Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        BlendMode::Opaque => None,
    }
}
fn lighting_uniform(
    snapshot: &crate::lighting::LightingSnapshot,
    texture: Option<&crate::lighting::TextureLightingSnapshot>,
    scale: f32,
) -> LightingUniform {
    let mut uniform = LightingUniform {
        values: [[0.; 4]; 60],
    };
    uniform.values[0] = snapshot.ambient;
    uniform.values[1] = [
        snapshot.viewport[0] * scale,
        snapshot.viewport[1] * scale,
        snapshot.lights.len() as f32,
        snapshot.shadow_segments.len() as f32,
    ];
    for (index, light) in snapshot
        .lights
        .iter()
        .take(crate::lighting::MAX_LIGHTS)
        .enumerate()
    {
        let base = 2 + index * 3;
        uniform.values[base] = [
            light.position_px[0] * scale,
            light.position_px[1] * scale,
            light.radius_px * scale,
            light.intensity,
        ];
        uniform.values[base + 1][0] = light.attenuation;
        uniform.values[base + 2] = light.color;
    }
    for (index, (a, b)) in snapshot
        .shadow_segments
        .iter()
        .take(crate::lighting::MAX_SHADOW_SEGMENTS)
        .enumerate()
    {
        uniform.values[26 + index] = [a[0] * scale, a[1] * scale, b[0] * scale, b[1] * scale];
    }
    uniform.values[59] = [
        0.,
        snapshot.camera_rotation.cos(),
        snapshot.camera_rotation.sin(),
        0.,
    ];
    let texture = texture
        .cloned()
        .unwrap_or(crate::lighting::TextureLightingSnapshot {
            normal_map: None,
            emission: [0.; 4],
            ambient_factor: 1.,
            lighting_enabled: true,
            normal_rotation: snapshot.camera_rotation,
        });
    uniform.values[58] = [
        texture.emission[0],
        texture.emission[1],
        texture.emission[2],
        texture.ambient_factor,
    ];
    uniform.values[59] = [
        f32::from(texture.normal_map.is_some()),
        texture.normal_rotation.cos(),
        texture.normal_rotation.sin(),
        f32::from(texture.lighting_enabled),
    ];
    uniform
}
fn create_shader_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    texture_layout: &wgpu::BindGroupLayout,
    shader_layout: &wgpu::BindGroupLayout,
    source: &str,
    blend: BlendMode,
) -> Result<wgpu::RenderPipeline, String> {
    let full_source = format!("{}\n{}", crate::shaders::WGSL_PREFIX, source);
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("A2D user WGSL shader"),
        source: wgpu::ShaderSource::Wgsl(full_source.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("A2D user shader pipeline layout"),
        bind_group_layouts: &[texture_layout, shader_layout],
        push_constant_ranges: &[],
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("A2D user shader pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: blend_state(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    if let Some(error) = pollster::block_on(device.pop_error_scope()) {
        Err(format!("WGSL pipeline validation failed: {error}"))
    } else {
        Ok(pipeline)
    }
}
fn create_lighting_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    texture_layout: &wgpu::BindGroupLayout,
    lighting_layout: &wgpu::BindGroupLayout,
    blend: BlendMode,
) -> Result<wgpu::RenderPipeline, String> {
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("A2D optional point light and shadow shader"),
        source: wgpu::ShaderSource::Wgsl(LIGHT_SHADER.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("A2D lighting pipeline layout"),
        bind_group_layouts: &[texture_layout, lighting_layout, texture_layout],
        push_constant_ranges: &[],
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("A2D point light pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: blend_state(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    if let Some(error) = pollster::block_on(device.pop_error_scope()) {
        Err(format!("A2D lighting pipeline validation failed: {error}"))
    } else {
        Ok(pipeline)
    }
}
impl Gpu {
    async fn new(window: Arc<Window>) -> Result<Self, AppError> {
        let window_size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window)
            .map_err(|e| AppError::Gpu(e.to_string()))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| AppError::Gpu("no compatible GPU adapter found".into()))?;
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("A2D device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .map_err(|e| AppError::Gpu(e.to_string()))?;
        let size = surface.get_capabilities(&adapter);
        let format = size.formats[0];
        let config = surface
            .get_default_config(
                &adapter,
                window_size.width.max(1),
                window_size.height.max(1),
            )
            .ok_or_else(|| AppError::Gpu("surface has no supported configuration".into()))?;
        let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("A2D 2D texture shader"),source:wgpu::ShaderSource::Wgsl("struct V{@location(0) p:vec2<f32>,@location(1) uv:vec2<f32>,@location(2) c:vec4<f32>};struct O{@builtin(position) p:vec4<f32>,@location(0) uv:vec2<f32>,@location(1) c:vec4<f32>};@group(0) @binding(0) var tex:texture_2d<f32>;@group(0) @binding(1) var samp:sampler;@vertex fn vs(v:V)->O{var o:O;o.p=vec4<f32>(v.p,0.0,1.0);o.uv=v.uv;o.c=v.c;return o;}@fragment fn fs(v:O)->@location(0) vec4<f32>{return textureSample(tex,samp,v.uv)*v.c;}".into())});
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("A2D texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("A2D user shader resource layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            (crate::shaders::UNIFORM_SLOTS * 16) as u64,
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let lighting_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("A2D optional lighting and shadow layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new((60 * 16) as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("A2D layout"),
            bind_group_layouts: &[&texture_layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |label, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let alpha_pipeline =
            make_pipeline("A2D alpha pipeline", Some(wgpu::BlendState::ALPHA_BLENDING));
        let additive_pipeline = make_pipeline(
            "A2D additive pipeline",
            Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::SrcAlpha,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
            }),
        );
        let opaque_pipeline = make_pipeline("A2D opaque pipeline", None);
        let white = make_gpu_texture(
            &device,
            &queue,
            &texture_layout,
            1,
            1,
            &[255, 255, 255, 255],
            Filter::Nearest,
            Wrap::Clamp,
        );
        let g = Self {
            _instance: instance,
            surface,
            device,
            queue,
            config,
            alpha_pipeline,
            additive_pipeline,
            opaque_pipeline,
            vertex_buffer: None,
            vertex_capacity: 0,
            staging: Vec::new(),
            texture_layout,
            textures: std::collections::HashMap::new(),
            render_textures: std::collections::HashMap::new(),
            shader_layout,
            shader_pipelines: std::collections::HashMap::new(),
            lighting_layout,
            lighting_pipelines: std::collections::HashMap::new(),
            post_pipeline: None,
            post_vertices: None,
            post_scene: None,
            post_scratch: None,
            white,
        };
        g.surface.configure(&g.device, &g.config);
        Ok(g)
    }
    fn resize(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config)
        }
    }
    fn ensure_post_targets(&mut self) {
        let matches = |target: &Option<GpuRenderTexture>| {
            target
                .as_ref()
                .is_some_and(|t| t.width == self.config.width && t.height == self.config.height)
        };
        if !matches(&self.post_scene) {
            self.post_scene = Some(make_gpu_render_texture(
                &self.device,
                &self.texture_layout,
                self.config.format,
                self.config.width,
                self.config.height,
            ));
        }
        if !matches(&self.post_scratch) {
            self.post_scratch = Some(make_gpu_render_texture(
                &self.device,
                &self.texture_layout,
                self.config.format,
                self.config.width,
                self.config.height,
            ));
        }
    }
    fn ensure_post_pipeline(&mut self) -> Result<(), AppError> {
        if self.post_pipeline.is_none() {
            self.post_pipeline = Some(
                create_shader_pipeline(
                    &self.device,
                    self.config.format,
                    &self.texture_layout,
                    &self.shader_layout,
                    POST_SHADER,
                    BlendMode::Opaque,
                )
                .map_err(AppError::Gpu)?,
            );
        }
        if self.post_vertices.is_none() {
            let vertices = [
                Vertex {
                    position: [-1., 1.],
                    uv: [0., 0.],
                    color: [1.; 4],
                },
                Vertex {
                    position: [1., 1.],
                    uv: [1., 0.],
                    color: [1.; 4],
                },
                Vertex {
                    position: [1., -1.],
                    uv: [1., 1.],
                    color: [1.; 4],
                },
                Vertex {
                    position: [-1., 1.],
                    uv: [0., 0.],
                    color: [1.; 4],
                },
                Vertex {
                    position: [1., -1.],
                    uv: [1., 1.],
                    color: [1.; 4],
                },
                Vertex {
                    position: [-1., -1.],
                    uv: [0., 1.],
                    color: [1.; 4],
                },
            ];
            self.post_vertices = Some(self.device.create_buffer_init(
                &wgpu::util::BufferInitDescriptor {
                    label: Some("A2D full-screen post-processing vertices"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                },
            ));
        }
        Ok(())
    }
    fn encode_post_processing(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        surface: &wgpu::TextureView,
        effects: &[crate::post_processing::EffectSnapshot],
        surface_seen: bool,
        clear_color: [f32; 4],
    ) {
        let scene = self.post_scene.as_ref().expect("post targets initialized");
        let scratch = self
            .post_scratch
            .as_ref()
            .expect("post targets initialized");
        let count = effects.len().max(1);
        for index in 0..count {
            let source = if index % 2 == 0 { scene } else { scratch };
            let output_view = if index + 1 == count {
                surface
            } else if index % 2 == 0 {
                &scratch.view
            } else {
                &scene.view
            };
            let uniforms = if let Some(effect) = effects.get(index) {
                effect.uniform()
            } else {
                let mut values = [[0.; 4]; 16];
                values[0][0] = 6.;
                values
            };
            let uniform_buffer =
                self.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("A2D post-processing effect parameters"),
                        contents: bytemuck::cast_slice(&uniforms),
                        usage: wgpu::BufferUsages::UNIFORM,
                    });
            let params = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("A2D post-processing parameters"),
                layout: &self.shader_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&self.white.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.white.sampler),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("A2D ordered post-processing effect"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if index + 1 == count {
                            if surface_seen {
                                wgpu::LoadOp::Load
                            } else {
                                wgpu::LoadOp::Clear(wgpu::Color {
                                    r: clear_color[0] as f64,
                                    g: clear_color[1] as f64,
                                    b: clear_color[2] as f64,
                                    a: clear_color[3] as f64,
                                })
                            }
                        } else {
                            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(
                self.post_pipeline
                    .as_ref()
                    .expect("post pipeline initialized"),
            );
            pass.set_vertex_buffer(
                0,
                self.post_vertices
                    .as_ref()
                    .expect("post vertices initialized")
                    .slice(..),
            );
            pass.set_bind_group(0, &source.bind_group, &[]);
            pass.set_bind_group(1, &params, &[]);
            pass.draw(0..6, 0..1);
        }
    }
    fn render(&mut self, s: &Scene, scale: f64) -> Result<(), AppError> {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(AppError::Gpu(e.to_string())),
        };
        let view = frame.texture.create_view(&Default::default());
        for batch in &s.batches {
            if let Some(target) = &batch.target {
                let id = target.texture.data.identity;
                self.render_textures.entry(id).or_insert_with(|| {
                    make_gpu_render_texture(
                        &self.device,
                        &self.texture_layout,
                        self.config.format,
                        target.width,
                        target.height,
                    )
                });
            }
            if let Some(texture) = &batch.texture {
                if texture.render_target {
                    self.render_textures
                        .entry(texture.identity)
                        .or_insert_with(|| {
                            make_gpu_render_texture(
                                &self.device,
                                &self.texture_layout,
                                self.config.format,
                                texture.width,
                                texture.height,
                            )
                        });
                } else {
                    let key = (texture.identity, batch.filter, batch.wrap);
                    if !self.textures.contains_key(&key) {
                        let gpu = make_gpu_texture(
                            &self.device,
                            &self.queue,
                            &self.texture_layout,
                            texture.width,
                            texture.height,
                            &texture.pixels,
                            batch.filter,
                            batch.wrap,
                        );
                        self.textures.insert(key, gpu);
                    }
                }
            }
            if let Some(shader) = &batch.shader {
                if let Some(texture) = &shader.texture {
                    if texture.data.render_target {
                        self.render_textures
                            .entry(texture.data.identity)
                            .or_insert_with(|| {
                                make_gpu_render_texture(
                                    &self.device,
                                    &self.texture_layout,
                                    self.config.format,
                                    texture.data.width,
                                    texture.data.height,
                                )
                            });
                    } else {
                        let key = (texture.data.identity, texture.filter, texture.wrap);
                        if !self.textures.contains_key(&key) {
                            let gpu = make_gpu_texture(
                                &self.device,
                                &self.queue,
                                &self.texture_layout,
                                texture.data.width,
                                texture.data.height,
                                &texture.data.pixels,
                                texture.filter,
                                texture.wrap,
                            );
                            self.textures.insert(key, gpu);
                        }
                    }
                }
                let key = (shader.id, blend_code(batch.blend));
                if !self.shader_pipelines.contains_key(&key) {
                    let pipeline = create_shader_pipeline(
                        &self.device,
                        self.config.format,
                        &self.texture_layout,
                        &self.shader_layout,
                        &shader.source,
                        batch.blend,
                    )
                    .map_err(AppError::Gpu)?;
                    self.shader_pipelines.insert(key, pipeline);
                }
            }
            if batch.lighting.is_some() {
                let code = blend_code(batch.blend);
                if !self.lighting_pipelines.contains_key(&code) {
                    let pipeline = create_lighting_pipeline(
                        &self.device,
                        self.config.format,
                        &self.texture_layout,
                        &self.lighting_layout,
                        batch.blend,
                    )
                    .map_err(AppError::Gpu)?;
                    self.lighting_pipelines.insert(code, pipeline);
                }
            }
        }
        let alive: std::collections::HashSet<u64> = s
            .batches
            .iter()
            .flat_map(|b| {
                [
                    b.texture.as_ref().map(|t| t.identity),
                    b.shader
                        .as_ref()
                        .and_then(|shader| shader.texture.as_ref().map(|t| t.data.identity)),
                ]
            })
            .flatten()
            .collect();
        self.textures.retain(|(id, _, _), _| alive.contains(id));
        let mut live_targets = s.resources.borrow().live_render_texture_identities();
        live_targets.extend(s.batches.iter().filter_map(|batch| {
            batch
                .target
                .as_ref()
                .map(|target| target.texture.data.identity)
        }));
        live_targets.extend(s.batches.iter().filter_map(|batch| {
            batch
                .shader
                .as_ref()
                .and_then(|shader| shader.texture.as_ref())
                .filter(|texture| texture.data.render_target)
                .map(|texture| texture.data.identity)
        }));
        live_targets.extend(s.batches.iter().filter_map(|batch| {
            batch
                .texture
                .as_ref()
                .filter(|texture| texture.render_target)
                .map(|texture| texture.identity)
        }));
        self.render_textures
            .retain(|id, _| live_targets.contains(id));
        let mut live_shaders = s.resources.borrow().shaders.live_ids();
        live_shaders.extend(
            s.batches
                .iter()
                .filter_map(|b| b.shader.as_ref().map(|shader| shader.id)),
        );
        self.shader_pipelines
            .retain(|(id, _), _| live_shaders.contains(id));
        let mut shader_bindings: Vec<Option<GpuShaderBinding>> =
            Vec::with_capacity(s.batches.len());
        for batch in &s.batches {
            let Some(shader) = &batch.shader else {
                shader_bindings.push(None);
                continue;
            };
            let uniform_buffer =
                self.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("A2D shader uniform slots"),
                        contents: bytemuck::cast_slice(&shader.uniforms),
                        usage: wgpu::BufferUsages::UNIFORM,
                    });
            let (view, sampler) = if let Some(texture) = &shader.texture {
                if texture.data.render_target {
                    let target = &self.render_textures[&texture.data.identity];
                    (&target.view, &target.sampler)
                } else {
                    let gpu =
                        &self.textures[&(texture.data.identity, texture.filter, texture.wrap)];
                    (&gpu.view, &gpu.sampler)
                }
            } else {
                (&self.white.view, &self.white.sampler)
            };
            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("A2D shader uniform and extra texture"),
                layout: &self.shader_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            });
            shader_bindings.push(Some(GpuShaderBinding {
                _uniform_buffer: uniform_buffer,
                bind_group,
            }));
        }
        let mut lighting_bindings: Vec<Option<GpuLightingBinding>> =
            Vec::with_capacity(s.batches.len());
        let mut normal_bind_groups: Vec<Option<wgpu::BindGroup>> =
            Vec::with_capacity(s.batches.len());
        for batch in &s.batches {
            let Some(snapshot) = &batch.lighting else {
                lighting_bindings.push(None);
                normal_bind_groups.push(None);
                continue;
            };
            let target_scale = if batch.target.is_some() {
                1.0
            } else {
                scale as f32
            };
            let uniform = lighting_uniform(snapshot, batch.texture_lighting.as_ref(), target_scale);
            let buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("A2D point light and shadow data"),
                    contents: bytemuck::bytes_of(&uniform),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("A2D point light and shadow binding"),
                layout: &self.lighting_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            let flat_pixels = [128u8, 128, 255, 255];
            let normal = if let Some(map) = batch
                .texture_lighting
                .as_ref()
                .and_then(|t| t.normal_map.as_ref())
            {
                make_gpu_texture_format(
                    &self.device,
                    &self.queue,
                    &self.texture_layout,
                    map.data.width,
                    map.data.height,
                    &map.data.pixels,
                    map.filter,
                    map.wrap,
                    wgpu::TextureFormat::Rgba8Unorm,
                )
            } else {
                make_gpu_texture_format(
                    &self.device,
                    &self.queue,
                    &self.texture_layout,
                    1,
                    1,
                    &flat_pixels,
                    Filter::Nearest,
                    Wrap::Clamp,
                    wgpu::TextureFormat::Rgba8Unorm,
                )
            };
            normal_bind_groups.push(Some(normal.bind_group));
            lighting_bindings.push(Some(GpuLightingBinding {
                _uniform_buffer: buffer,
                bind_group,
            }));
        }
        self.staging.clear();
        let logical_width = self.config.width as f32 / scale.max(0.01) as f32;
        let logical_height = self.config.height as f32 / scale.max(0.01) as f32;
        self.staging.extend(s.vertices.iter().map(|v| Vertex {
            position: [0.0, 0.0],
            uv: v.uv,
            color: v.color,
        }));
        for batch in &s.batches {
            let (width, height) = batch
                .target
                .as_ref()
                .map_or((logical_width, logical_height), |t| {
                    (t.width as f32, t.height as f32)
                });
            for i in batch.start as usize..batch.end as usize {
                let v = s.vertices[i];
                self.staging[i].position = [
                    v.position[0] * 2.0 / width - 1.0,
                    1.0 - v.position[1] * 2.0 / height,
                ];
            }
        }
        if !self.staging.is_empty() {
            let bytes = (self.staging.len() * std::mem::size_of::<Vertex>()) as u64;
            if bytes > self.vertex_capacity {
                self.vertex_capacity = bytes.next_power_of_two().max(256);
                self.vertex_buffer = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("A2D reusable frame vertices"),
                    size: self.vertex_capacity,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            if let Some(buffer) = &self.vertex_buffer {
                self.queue
                    .write_buffer(buffer, 0, bytemuck::cast_slice(&self.staging));
            }
        }
        let mut enc = self.device.create_command_encoder(&Default::default());
        let bg = s.background.linear();
        let has_post = s.batches.iter().any(|batch| batch.post_process_capture);
        let has_lighting = s.batches.iter().any(|batch| batch.lighting.is_some());
        if !has_lighting && !s.resources.borrow().lighting.is_initialized() {
            self.lighting_pipelines.clear();
        }
        if has_post {
            self.ensure_post_targets();
            self.ensure_post_pipeline()?;
        } else if !s.resources.borrow().post_processing.initialized() {
            self.post_scene = None;
            self.post_scratch = None;
            self.post_pipeline = None;
            self.post_vertices = None;
        }
        let mut seen_targets = std::collections::HashSet::new();
        let mut surface_seen = false;
        let mut index = 0;
        while index < s.batches.len() {
            let routed_target = |batch: &DrawBatch| {
                batch
                    .target
                    .as_ref()
                    .map(|t| t.texture.data.identity)
                    .or_else(|| batch.post_process_capture.then_some(POST_TARGET_ID))
            };
            let target_id = routed_target(&s.batches[index]);
            let mut end = index + 1;
            while end < s.batches.len()
                && routed_target(&s.batches[end]) == target_id
                && !s
                    .post_process_boundaries
                    .iter()
                    .any(|boundary| boundary.batch_index == end)
            {
                end += 1;
            }
            let (pass_view, width, height, load) = if target_id == Some(POST_TARGET_ID) {
                let target = self.post_scene.as_ref().expect("post targets initialized");
                let load = if seen_targets.insert(POST_TARGET_ID) {
                    wgpu::LoadOp::Clear(wgpu::Color {
                        r: bg[0] as f64,
                        g: bg[1] as f64,
                        b: bg[2] as f64,
                        a: bg[3] as f64,
                    })
                } else {
                    wgpu::LoadOp::Load
                };
                (&target.view, target.width, target.height, load)
            } else if let Some(id) = target_id {
                let target = &self.render_textures[&id];
                let load = if seen_targets.insert(id) {
                    let c = s.batches[index]
                        .target
                        .as_ref()
                        .expect("target batch")
                        .clear
                        .linear();
                    wgpu::LoadOp::Clear(wgpu::Color {
                        r: c[0] as f64,
                        g: c[1] as f64,
                        b: c[2] as f64,
                        a: c[3] as f64,
                    })
                } else {
                    wgpu::LoadOp::Load
                };
                (&target.view, target.width, target.height, load)
            } else {
                let load = if surface_seen {
                    wgpu::LoadOp::Load
                } else {
                    surface_seen = true;
                    wgpu::LoadOp::Clear(wgpu::Color {
                        r: bg[0] as f64,
                        g: bg[1] as f64,
                        b: bg[2] as f64,
                        a: bg[3] as f64,
                    })
                };
                (&view, self.config.width, self.config.height, load)
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("A2D ordered render target pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: pass_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            if let Some(v) = &self.vertex_buffer {
                pass.set_vertex_buffer(0, v.slice(..));
                for (local_index, batch) in s.batches[index..end].iter().enumerate() {
                    if batch.lighting.is_some() {
                        pass.set_pipeline(&self.lighting_pipelines[&blend_code(batch.blend)]);
                    } else if let Some(shader) = &batch.shader {
                        pass.set_pipeline(
                            &self.shader_pipelines[&(shader.id, blend_code(batch.blend))],
                        );
                    } else {
                        match batch.blend {
                            BlendMode::Alpha => pass.set_pipeline(&self.alpha_pipeline),
                            BlendMode::Additive => pass.set_pipeline(&self.additive_pipeline),
                            BlendMode::Opaque => pass.set_pipeline(&self.opaque_pipeline),
                        }
                    }
                    let (x, y, w, h) = batch.scissor.map_or((0, 0, width, height), |r| {
                        r.to_physical(if target_id.is_some() { 1.0 } else { scale }, width, height)
                    });
                    if w == 0 || h == 0 {
                        continue;
                    }
                    pass.set_scissor_rect(x, y, w, h);
                    let bind = if let Some(texture) = &batch.texture {
                        if texture.render_target {
                            &self.render_textures[&texture.identity].bind_group
                        } else {
                            &self.textures[&(texture.identity, batch.filter, batch.wrap)].bind_group
                        }
                    } else {
                        &self.white.bind_group
                    };
                    pass.set_bind_group(0, bind, &[]);
                    if batch.lighting.is_some() {
                        if let Some(binding) = &lighting_bindings[index + local_index] {
                            pass.set_bind_group(1, &binding.bind_group, &[]);
                            if let Some(normal) = &normal_bind_groups[index + local_index] {
                                pass.set_bind_group(2, normal, &[]);
                            }
                        }
                    } else if batch.shader.is_some() {
                        if let Some(shader_bind) = &shader_bindings[index + local_index] {
                            pass.set_bind_group(1, &shader_bind.bind_group, &[]);
                        }
                    }
                    pass.draw(batch.start..batch.end, 0..1);
                }
            }
            drop(pass);
            if let Some(boundary) = s
                .post_process_boundaries
                .iter()
                .find(|boundary| boundary.batch_index == end)
            {
                self.encode_post_processing(&mut enc, &view, &boundary.effects, surface_seen, bg);
                surface_seen = true;
                seen_targets.remove(&POST_TARGET_ID);
            }
            index = end;
        }
        if !surface_seen {
            let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("A2D clear surface"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: bg[0] as f64,
                            g: bg[1] as f64,
                            b: bg[2] as f64,
                            a: bg[3] as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
        }
        self.queue.submit(Some(enc.finish()));
        frame.present();
        Ok(())
    }
}

#[cfg(test)]
mod viewport_tests {
    use super::logical_viewport_size;

    #[test]
    fn logical_viewport_tracks_physical_drawable_at_dpi_and_resize() {
        assert_eq!(logical_viewport_size(1100, 619, 1.25), Some((880, 495)));
        assert_eq!(logical_viewport_size(1200, 675, 1.25), Some((960, 540)));
        assert_eq!(logical_viewport_size(1200, 0, 1.25), None);
        assert_eq!(logical_viewport_size(1200, 675, 0.0), None);
    }
}
