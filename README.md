# Computer Graphics Exercise

计算机图形学课程作业练习项目，使用纯 Rust 实现。

## 项目结构

```
src/
├── lib.rs              # 渲染器框架：RenderConfig + Renderer
├── wgpu_ctx.rs         # WGPU 上下文封装（设备/管线/缓冲区）
├── vertex.rs           # 顶点类型定义与布局辅助函数
├── img_utils.rs        # 图像加载工具
└── bin/
    └── 1_draw_line_cube/
        ├── draw_line_cube_ppm.rs    # 纯软件光栅化：Bresenham 画线 → PPM 输出
        └── draw_line_cube_wgpu.rs   # WGPU 硬件加速：透视投影 → 线框立方体
```

## 作业列表

### 实验1：线框立方体 (Draw Line Cube)

分别用纯软件光栅化和 WGPU 两种方式绘制透视投影的线框立方体。

- **PPM 版本** — 纯 CPU 实现 Bresenham 直线算法，输出 `.ppm` 图片文件

```bash
cargo run --bin 1_draw_line_cube_ppm
# 输出 cube.ppm
```

- **WGPU 版本** — CPU 端透视投影 → NDC 坐标，GPU 端绘制线框

```bash
cargo run --bin 1_draw_line_cube_wgpu
# 打开窗口实时渲染
```

## 架构说明

### RenderConfig

通过 `RenderConfig` 在运行时配置渲染参数，支持不同作业复用同一个 `Renderer` 框架：

```rust
let config = RenderConfig {
    title: "窗口标题".into(),
    shader_path: "shader.wgsl".into(),
    vertex_bytes,              // 顶点数据（原始字节）
    vertex_buffer_layout,      // 顶点缓冲区布局
    index_bytes,               // 索引数据（原始字节）
    index_format: wgpu::IndexFormat::Uint16,
    index_count: indices.len() as u32,
    primitive_topology: wgpu::PrimitiveTopology::LineList,
    clear_color: wgpu::Color { r: 0.43, g: 0.43, b: 0.43, a: 1.0 },
};

let mut renderer = Renderer::new();
renderer.set_config(config);
renderer.run()?;
```

### 渲染流程

```
RenderConfig (用户配置)
    ↓
Renderer::set_config()
    ↓
Renderer::run() → ApplicationHandler::resumed()
    ↓
WgpuCtx::new(window, config)
    ├── 创建 Surface / Device / Queue
    ├── 从 config 创建 VertexBuffer + IndexBuffer
    ├── 从 config 加载 Shader 并创建 RenderPipeline
    └── 存储绘制参数 (clear_color, index_count, ...)
    ↓
每帧 draw(): 清屏 → 设置管线/缓冲区 → draw_indexed → present
```

## 依赖

| 库 | 用途 |
|---|---|
| [wgpu](https://github.com/gfx-rs/wgpu) | GPU 渲染后端 |
| [winit](https://github.com/rust-windowing/winit) | 窗口管理与事件循环 |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 零拷贝字节转换（Pod/Cast） |
| [image](https://github.com/image-rs/image) | 图像加载 |
| [pollster](https://github.com/zesterer/pollster) | block_on 异步执行器 |
