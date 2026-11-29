//! GPU 档（档二）：wgpu 扩散 stencil。
//!
//! **实验性、默认关**（运行时 `--gpu` 开关，且须用 `--features gpu` 编译）。
//! 诚实标注（与设计方案一致）：
//! - 只在 `GRID ≥ 512`（≥512² 格）时允许运行；更小网格**拒绝**——GPU 喂不饱（利用率 <5%）
//!   且有本机 TDR 崩桌面风险（见 [[mc-blackscreen-gpu-tdr]]）。
//! - 用 **f32** 存储/运算（WGSL 的 `f64` 需 `FLOAT64` 特性，消费级 GPU 不支持或极慢），
//!   因此 **不满足 CPU f64 路径的 1e-9 守恒保证**，结果与 CPU **不逐 bit 相同**。
//! - 用途：大规模网格（≥512²）的性能探索；**不用于**可复现科学测量（K1 守恒杀线在 GPU 路径跳过）。

use super::*;

/// WGSL uniform 布局须 16 字节对齐，这里用 padding 补到 16 字节。
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuParams {
    grid: u32,
    keep: f32,
    share: f32,
    _pad: u32,
}

/// 5 点扩散 stencil：`dst[i] = keep*self + share*(n+s+e+w)`，与 CPU 路径同一公式。
const SHADER: &str = r#"
struct Params {
    grid: u32,
    keep: f32,
    share: f32,
    _pad: u32,
};

@group(0) @binding(0) var<storage, read> src: array<f32>;
@group(0) @binding(1) var<storage, read_write> dst: array<f32>;
@group(0) @binding(2) var<uniform> params: Params;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    let n = params.grid * params.grid;
    if (i >= n) { return; }
    let g = params.grid;
    let x = i % g;
    let z = i / g;
    let north = src[((z + g - 1u) % g) * g + x];
    let south = src[((z + 1u) % g) * g + x];
    let east  = src[z * g + (x + 1u) % g];
    let west  = src[z * g + (x + g - 1u) % g];
    let self_e = src[i];
    dst[i] = params.keep * self_e + params.share * (north + south + east + west);
}
"#;

/// 用 GPU 跑一步扩散：读 `energy` 旧值，就地写回新值（f64 → f32 → stencil → f64）。
/// 返回 `Err(拒绝/初始化/执行原因)`。
pub fn diffuse_gpu<P: Params>(energy: &mut [f64]) -> Result<(), String> {
    if P::GRID < 512 {
        return Err(format!(
            "GPU 档拒绝：GRID={} < 512。GPU 扩散在 <512² 下喂不饱（利用率<5%）且有 TDR 崩桌面风险，需 GRID≥512。",
            P::GRID
        ));
    }
    let n = P::GRID * P::GRID;
    let keep = (1.0 - P::D) as f32;
    let share = (P::D / 4.0) as f32;

    // f64 → f32（诚实：丢精度，GPU 档不承诺 1e-9 守恒）。
    let f32_in: Vec<f32> = energy.iter().map(|&e| e as f32).collect();

    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        ..Default::default()
    }))
    .ok_or_else(|| "GPU 档：找不到可用 adapter（无 GPU 或驱动不可用）".to_string())?;

    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("cellflesh-diffusion"),
            ..Default::default()
        },
        None,
    ))
    .map_err(|e| format!("GPU 档：request_device 失败：{e:?}"))?;

    let byte_len = (n * 4) as u64;
    let src_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diff-src"),
        size: byte_len,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let dst_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diff-dst"),
        size: byte_len,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diff-readback"),
        size: byte_len,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    queue.write_buffer(&src_buf, 0, f32_bytes(&f32_in));

    let params = GpuParams {
        grid: P::GRID as u32,
        keep,
        share,
        _pad: 0,
    };
    let params_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diff-params"),
        size: std::mem::size_of::<GpuParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(
        &params_buf,
        0,
        unsafe {
            std::slice::from_raw_parts(
                &params as *const GpuParams as *const u8,
                std::mem::size_of::<GpuParams>(),
            )
        },
    );

    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("diffusion-stencil"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("diffusion"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let bgl = pipeline.get_bind_group_layout(0);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("diffusion-bg"),
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: src_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: dst_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: params_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("diff-enc") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("diff-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((n as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&dst_buf, 0, &read_buf, 0, byte_len);
    queue.submit(Some(encoder.finish()));

    // 读回。
    let slice = read_buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv()
        .map_err(|_| "GPU 档：readback 通道断开".to_string())?
        .map_err(|e| format!("GPU 档：map_async 失败：{e:?}"))?;
    let data = slice.get_mapped_range();

    for (i, chunk) in data.chunks_exact(4).enumerate() {
        energy[i] = f32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f64;
    }
    drop(data);
    read_buf.unmap();

    Ok(())
}

#[inline]
fn f32_bytes(v: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) }
}
