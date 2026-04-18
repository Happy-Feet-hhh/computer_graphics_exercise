use computer_graphics_exercise::{RenderConfig, Renderer};
use winit::error::EventLoopError;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
struct LineVertex {
    pos: [f32; 2],
}

unsafe impl bytemuck::Zeroable for LineVertex {}
unsafe impl bytemuck::Pod for LineVertex {}

const VERTICES: [Vec3; 8] = [
    Vec3 { x: 1., y: 1., z: 1. },
    Vec3 { x: -1., y: 1., z: 1. },
    Vec3 { x: 1., y: -1., z: 1. },
    Vec3 { x: -1., y: -1., z: 1. },
    Vec3 { x: 1., y: 1., z: -1. },
    Vec3 { x: -1., y: 1., z: -1. },
    Vec3 { x: 1., y: -1., z: -1. },
    Vec3 { x: -1., y: -1., z: -1. },
];

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 3), (3, 2), (2, 0),
    (4, 5), (5, 7), (7, 6), (6, 4),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

const CAMERA: Vec3 = Vec3 { x: 2., y: 3., z: 5. };
const CANVAS_W: f32 = 800.0;
const CANVAS_H: f32 = 600.0;
const SCALE: f32 = 200.0;

fn project(v: Vec3) -> [f32; 2] {
    let x = v.x - CAMERA.x;
    let y = v.y - CAMERA.y;
    let z = v.z - CAMERA.z;
    let u = x / z;
    let vv = y / z;
    let sx = CANVAS_W / 2.0 + u * SCALE;
    let sy = CANVAS_H / 2.0 - vv * SCALE;
    [sx / CANVAS_W * 2.0 - 1.0, 1.0 - sy / CANVAS_H * 2.0]
}

fn line_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<LineVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[wgpu::VertexAttribute {
            offset: 0,
            shader_location: 0,
            format: wgpu::VertexFormat::Float32x2,
        }],
    }
}

fn main() -> Result<(), EventLoopError> {
    let projected: Vec<LineVertex> = VERTICES
        .iter()
        .map(|v| LineVertex { pos: project(*v) })
        .collect();
    let vertex_bytes: Vec<u8> = bytemuck::cast_slice(&projected).to_vec();

    let indices: Vec<u16> = CUBE_EDGES
        .iter()
        .flat_map(|&(a, b)| [a as u16, b as u16])
        .collect();
    let index_bytes: Vec<u8> = bytemuck::cast_slice(&indices).to_vec();

    let config = RenderConfig {
        title: "线框立方体".to_string(),
        shader_path: "shader_line_cube.wgsl".to_string(),
        vertex_bytes,
        vertex_buffer_layout: line_vertex_layout(),
        index_bytes,
        index_format: wgpu::IndexFormat::Uint16,
        index_count: indices.len() as u32,
        primitive_topology: wgpu::PrimitiveTopology::LineList,
        clear_color: wgpu::Color {
            r: 0.431,
            g: 0.431,
            b: 0.431,
            a: 1.0,
        },
    };

    let mut renderer = Renderer::new();
    renderer.set_config(config);
    renderer.run()?;
    Ok(())
}
