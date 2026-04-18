use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::wgpu_ctx::WgpuCtx;

pub mod img_utils;
pub mod vertex;
pub mod wgpu_ctx;

pub struct RenderConfig {
    pub title: String,
    pub shader_path: String,
    pub vertex_bytes: Vec<u8>,
    pub vertex_buffer_layout: wgpu::VertexBufferLayout<'static>,
    pub index_bytes: Vec<u8>,
    pub index_format: wgpu::IndexFormat,
    pub index_count: u32,
    pub primitive_topology: wgpu::PrimitiveTopology,
    pub clear_color: wgpu::Color,
}

pub struct Renderer<'window> {
    event_loop: Option<EventLoop<()>>,
    window: Option<Arc<Window>>,
    wgpu_ctx: Option<WgpuCtx<'window>>,
    config: Option<RenderConfig>,
}

impl<'window> Renderer<'window> {
    pub fn new() -> Self {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Poll);

        Self {
            event_loop: Some(event_loop),
            window: None,
            wgpu_ctx: None,
            config: None,
        }
    }

    pub fn set_config(&mut self, config: RenderConfig) {
        self.config = Some(config);
    }

    pub fn run(&mut self) -> Result<(), EventLoopError> {
        let event_loop = self.event_loop.take().unwrap();
        event_loop.run_app(self)
    }
}

impl<'window> ApplicationHandler for Renderer<'window> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let config = self
                .config
                .take()
                .expect("请先调用 set_config() 设置渲染配置!");
            let win_attr = Window::default_attributes().with_title(&config.title);
            let window = Arc::new(
                event_loop.create_window(win_attr).expect("创建窗口失败."),
            );
            self.window = Some(window.clone());
            let wgpu_ctx = WgpuCtx::new(window, config);
            self.wgpu_ctx = Some(wgpu_ctx);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let (Some(wgpu_ctx), Some(window)) =
                    (self.wgpu_ctx.as_mut(), self.window.as_ref())
                {
                    wgpu_ctx.resize((new_size.width, new_size.height));
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(wgpu_ctx) = self.wgpu_ctx.as_mut() {
                    wgpu_ctx.draw();
                }
            }
            _ => (),
        }
    }
}
