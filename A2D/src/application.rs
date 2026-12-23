use crate::Color;
use crate::camera::Camera2D;
use crate::geometry::{BlendMode, ScissorRect, Vertex};
use crate::input::{Cursor, SharedInput, key_id, mouse_id};
use algo::{
    Diagnostic, NativeContext,
    interpreter::Value,
    types::{DeclaredType, SimpleType},
};
use std::sync::Arc;
use thiserror::Error;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, Ime, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawBatch {
    pub start: u32,
    pub end: u32,
    pub blend: BlendMode,
    pub scissor: Option<ScissorRect>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneGeometryError {
    VertexLimit,
    NonFiniteTransform,
}
#[derive(Debug, Clone)]
pub struct Scene {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub background: Color,
    pub vertices: Vec<Vertex>,
    pub batches: Vec<DrawBatch>,
    pub blend: BlendMode,
    pub line_width: f32,
    pub scissor: Option<ScissorRect>,
    pub(crate) scissor_stack: Vec<Option<ScissorRect>>,
    pub camera: Option<Camera2D>,
    pub(crate) camera_stack: Vec<Option<Camera2D>>,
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
    }
    pub fn push_geometry(&mut self, mut vertices: Vec<Vertex>) -> Result<(), SceneGeometryError> {
        if vertices.is_empty() {
            return Ok(());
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
        self.vertices.extend(vertices);
        let end = self.vertices.len() as u32;
        if let Some(last) = self.batches.last_mut() {
            if last.end == start && last.blend == self.blend && last.scissor == self.scissor {
                last.end = end;
                return Ok(());
            }
        }
        self.batches.push(DrawBatch {
            start,
            end,
            blend: self.blend,
            scissor: self.scissor,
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
        if !self.camera_stack.is_empty() {
            tracing::warn!(
                depth = self.camera_stack.len(),
                "Unclosed Camera2D scopes were restored at end of Draw"
            );
            self.camera_stack.clear();
        }
        self.camera = None;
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
        scene,
        input,
        window: None,
        gpu: None,
        error: None,
        context: Some(context),
        last_frame: std::time::Instant::now(),
        next_frame: std::time::Instant::now(),
        initialized: false,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| Diagnostic::runtime(format!("A2D event loop: {e}"), span))?;
    match app.error {
        Some(e) => Err(Diagnostic::runtime(e, span)),
        None => Ok(()),
    }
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
                if let Some(g) = &mut self.gpu {
                    g.resize(size.width, size.height)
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
                            self.scene.borrow_mut().clear_frame();
                            let draw_result = context.invoke_procedure_callback(
                                "Draw",
                                &[],
                                algo::lexer::Span::new(0, 0),
                            );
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
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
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
    }
    #[test]
    fn nested_camera_scopes_restore_and_unclosed_or_unmatched_scopes_are_safe() {
        let mut scene = Scene {
            title: String::new(),
            width: 100,
            height: 100,
            background: Color::BLACK,
            vertices: Vec::new(),
            batches: Vec::new(),
            blend: BlendMode::Alpha,
            line_width: 1.,
            scissor: None,
            scissor_stack: Vec::new(),
            camera: None,
            camera_stack: Vec::new(),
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
        let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("A2D 2D shader"),source:wgpu::ShaderSource::Wgsl("struct V{@location(0) p:vec2<f32>,@location(1) c:vec4<f32>};struct O{@builtin(position) p:vec4<f32>,@location(0) c:vec4<f32>};@vertex fn vs(v:V)->O{var o:O;o.p=vec4<f32>(v.p,0.0,1.0);o.c=v.c;return o;}@fragment fn fs(v:O)->@location(0) vec4<f32>{return v.c;}".into())});
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("A2D layout"),
            bind_group_layouts: &[],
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
                        attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x4],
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
        self.staging.clear();
        let logical_width = self.config.width as f32 / scale.max(0.01) as f32;
        let logical_height = self.config.height as f32 / scale.max(0.01) as f32;
        self.staging.extend(s.vertices.iter().map(|v| Vertex {
            position: [
                v.position[0] * 2.0 / logical_width - 1.0,
                1.0 - v.position[1] * 2.0 / logical_height,
            ],
            color: v.color,
        }));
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
        {
            let bg = s.background.linear();
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("A2D frame"),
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
            if let Some(v) = &self.vertex_buffer {
                pass.set_vertex_buffer(0, v.slice(..));
                for batch in &s.batches {
                    match batch.blend {
                        BlendMode::Alpha => pass.set_pipeline(&self.alpha_pipeline),
                        BlendMode::Additive => pass.set_pipeline(&self.additive_pipeline),
                        BlendMode::Opaque => pass.set_pipeline(&self.opaque_pipeline),
                    }
                    let (x, y, w, h) = batch
                        .scissor
                        .map_or((0, 0, self.config.width, self.config.height), |r| {
                            r.to_physical(scale, self.config.width, self.config.height)
                        });
                    if w == 0 || h == 0 {
                        continue;
                    }
                    pass.set_scissor_rect(x, y, w, h);
                    pass.draw(batch.start..batch.end, 0..1);
                }
            }
        }
        self.queue.submit(Some(enc.finish()));
        frame.present();
        Ok(())
    }
}
