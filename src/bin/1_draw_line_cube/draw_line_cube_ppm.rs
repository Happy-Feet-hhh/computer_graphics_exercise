// PPM 文件内容如下：
// P3
// 800 600
// 255
// 110 110 110
// 110 110 110
// 110 110 110
// 110 110 110
// ...


/// 帧缓冲：纯软件光栅化像素画布
struct FrameBuffer {
    width: usize,
    height: usize,
    // 像素格式：(R, G, B)，0~255
    pixels: Vec<(u8, u8, u8)>,
}

impl FrameBuffer {
    /// 创建空白帧缓冲
    fn new(width: usize, height: usize) -> Self {
        let pixels = vec![(0, 0, 0); width * height]; // 黑色背景
        FrameBuffer { width, height, pixels }
    }

    /// 清空画布为指定颜色
    fn clear(&mut self, r: u8, g: u8, b: u8) {
        for p in &mut self.pixels {
            *p = (r, g, b);
        }
    }

    /// 画一个点（安全边界检查）
    fn draw_pixel(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = y as usize * self.width + x as usize;
            self.pixels[idx] = (r, g, b);
        }
    }

    /// Bresenham 直线算法：纯光栅化画线（核心）
    fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, r: u8, g: u8, b: u8) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.draw_pixel(x0, y0, r, g, b);
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// 输出为 PPM 图片（纯文本格式，系统可直接打开）
    fn save_ppm(&self, path: &str) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;

        let mut file = File::create(path)?;
        writeln!(file, "P3")?; // 2. PPM格式标识：P3 = 纯文本RGB格式
        writeln!(file, "{} {}", self.width, self.height)?;  // 3. 画布宽高（像素数）
        writeln!(file, "255")?; // 4. 颜色分量最大值（0~255，固定值）

        // 5. 遍历所有像素，写入RGB值
        for &(r, g, b) in &self.pixels {
            writeln!(file, "{} {} {}", r, g, b)?;
        }
        Ok(())
    }
}

/// 三维向量结构体
#[derive(Debug, Copy, Clone)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}


// 立方体的坐标
const VERTICES: [Vec3; 8] = [
    Vec3{ x: 1., y: 1., z: 1. },       // A: ( 1,  1,  1)
    Vec3{ x: -1., y: 1., z: 1. },      // B: (-1,  1,  1)
    Vec3{ x: 1., y: -1., z: 1. },      // C: ( 1, -1,  1)
    Vec3{ x: -1., y: -1., z: 1. },     // D: (-1, -1,  1)
    Vec3{ x: 1., y: 1., z: -1. },      // E: ( 1,  1, -1)
    Vec3{ x: -1., y: 1., z: -1. },     // F: (-1,  1, -1)
    Vec3{ x: 1., y: -1., z: -1. },     // G: ( 1, -1, -1)
    Vec3{ x: -1., y: -1., z: -1. },    // H: (-1, -1, -1)
];

// 立方体12条边（顶点索引对）
const CUBE_EDGES: [(usize, usize); 12] = [
    (0,1), (1,3), (3,2), (2,0), // 正面
    (4,5), (5,7), (7,6), (6,4), // 背面
    (0,4), (1,5), (2,6), (3,7), // 连接面
];

// 相机的坐标
const CAMERA_LOCATION: Vec3 = Vec3{ x: 2., y: 3., z: 5. }; // c = (2, 3, 5)

// 获取uv坐标的复制函数
fn from_xyz_get_uv(vertex: Vec3) -> (f32, f32) {
    // 得到以相机位置为原点的目标顶点的x和y坐标, 以及z坐标(距离)，即转成「以相机为原点」的相对坐标
    let x = vertex.x - CAMERA_LOCATION.x;
    let y = vertex.y - CAMERA_LOCATION.y;
    let z = vertex.z - CAMERA_LOCATION.z;

    // 透视除法：把3D坐标投射到2D平面（简单版透视投影）模拟人眼的 “近大远小”
    let u = x / z;
    let v = y / z;

    (u, v)
}

/// UV 坐标 → 屏幕像素坐标（映射到画布中心）
fn uv_to_screen(uv: (f32, f32), width: usize, height: usize) -> (i32, i32) {
    let scale = 200.0; // 1. 缩放系数：把小范围的UV放大到可见尺寸
    let cx = width as f32 / 2.0;    // 2. 画布中心的X坐标（800/2=400）
    let cy = height as f32 / 2.0;   // 2. 画布中心的Y坐标（600/2=300）
    let x = cx + uv.0 * scale;  // 3. UV→画布X：居中+缩放
    // 3D空间Y轴向上，所以这里要翻转
    let y = cy - uv.1 * scale;  // 4. UV→画布Y：居中+缩放+Y轴翻转
    (x as i32, y as i32)    // 5. 转成整数像素坐标
}

fn main() -> std::io::Result<()> {
    // 1. 创建 800x600 帧缓冲
    let mut fb = FrameBuffer::new(800, 600);
    fb.clear(110, 110, 110); // 灰色背景

    // 2. 遍历立方体12条边，逐边画线
    for &(i, j) in &CUBE_EDGES {
        let v0 = VERTICES[i];   // 取边的起点3D坐标
        let v1 = VERTICES[j];   // 取边的终点3D坐标
        
        // 3D→UV（透视投影）
        let uv0 = from_xyz_get_uv(v0);
        let uv1 = from_xyz_get_uv(v1);
        
        // UV→像素坐标
        let (x0, y0) = uv_to_screen(uv0, fb.width, fb.height);
        let (x1, y1) = uv_to_screen(uv1, fb.width, fb.height);
        
        // 画白色直线
        fb.draw_line(x0, y0, x1, y1, 255, 255, 255); // 白色线
    }

    // 3. 保存为 PPM 图片
    fb.save_ppm("cube.ppm")?;
    println!("立方体渲染完成！已生成 cube.ppm 文件");

    Ok(())
}
