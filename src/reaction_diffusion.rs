//! 反应扩散系统（Gray-Scott 模型）：教科书级复刻（Turing 斑图形成）。
//!
//! 两种化学物质 U、V 的反应扩散：
//! `∂U/∂t = Du·∇²U − U·V² + F·(1−U)`，`∂V/∂t = Dv·∇²V + U·V² − (F+k)·V`。
//! 用有限差分在网格上模拟，从随机扰动涌现出斑点/条纹斑图（自组织）。

/// Gray-Scott 反应扩散（方形网格，有限差分）。
#[derive(Debug, Clone)]
pub struct GrayScott {
    u: Vec<Vec<f64>>,
    v: Vec<Vec<f64>>,
    size: usize,
}

impl GrayScott {
    /// 初始：U 均匀 1（加小噪声），V 中心小方块 = 1。
    pub fn new(size: usize, seed: u64) -> Self {
        use rand::rngs::StdRng;
        use rand::{Rng, SeedableRng};
        let mut rng = StdRng::seed_from_u64(seed);
        let mut u = vec![vec![0.0; size]; size];
        let v = vec![vec![0.0; size]; size];
        for row in u.iter_mut() {
            for cell in row.iter_mut() {
                *cell = 1.0 + rng.gen_range(-0.01..0.01);
            }
        }
        let mut gs = Self { u, v, size };
        // 中心区域 V 随机种子（够大以支撑反应增长，形成斑图）。
        let c = size / 2;
        let r = size / 3;
        for y in c - r..=c + r {
            for x in c - r..=c + r {
                gs.v[y][x] = if rng.gen_bool(0.5) { 1.0 } else { 0.0 };
            }
        }
        gs
    }

    /// 一步有限差分（标准斑点参数 Du=0.16, Dv=0.08, F=0.035, k=0.065）。
    pub fn step(&mut self) {
        let du = 0.16;
        let dv = 0.08;
        let feed = 0.035;
        let kill = 0.065;
        let dt = 1.0;
        let n = self.size as i32;

        let lap = |grid: &Vec<Vec<f64>>, x: i32, y: i32| -> f64 {
            // 5 点拉普拉斯（toroidal 边界）。
            let idx = |c: i32| ((c % n) + n) % n;
            let c = grid[y as usize][x as usize];
            let l = grid[y as usize][idx(x - 1) as usize];
            let r = grid[y as usize][idx(x + 1) as usize];
            let u = grid[idx(y - 1) as usize][x as usize];
            let d = grid[idx(y + 1) as usize][x as usize];
            l + r + u + d - 4.0 * c
        };

        let mut nu = self.u.clone();
        let mut nv = self.v.clone();
        for y in 0..self.size {
            for x in 0..self.size {
                let (xi, yi) = (x as i32, y as i32);
                let u = self.u[y][x];
                let v = self.v[y][x];
                let reaction = u * v * v;
                nu[y][x] = u + (du * lap(&self.u, xi, yi) - reaction + feed * (1.0 - u)) * dt;
                nv[y][x] = v + (dv * lap(&self.v, xi, yi) + reaction - (feed + kill) * v) * dt;
            }
        }
        self.u = nu;
        self.v = nv;
    }

    /// V 的活跃细胞数（V > 0.2），反映斑图结构。
    pub fn active_cells(&self) -> usize {
        self.v
            .iter()
            .flatten()
            .filter(|&&v| v > 0.2)
            .count()
    }

    /// V 的空间方差（斑图有结构 → 方差显著）。
    pub fn v_variance(&self) -> f64 {
        let flat: Vec<f64> = self.v.iter().flatten().copied().collect();
        let mean = flat.iter().sum::<f64>() / flat.len() as f64;
        flat.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / flat.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 从中心小方块扩散成斑图：活跃细胞数增长但不成全填充。
    #[test]
    fn grayscott_forms_patterns() {
        let mut gs = GrayScott::new(64, 42);
        for _ in 0..3000 {
            gs.step();
        }
        let active = gs.active_cells();
        // 中心区域随机种子扩散成斑图，活跃数应在中间范围（形成斑点但非全填充）。
        assert!(
            active > 200 && active < 64 * 64 / 2,
            "应形成斑图，活跃细胞 {}",
            active
        );
    }

    /// 数值稳定：U、V 值保持在合理范围（不爆炸）。
    #[test]
    fn grayscott_is_numerically_stable() {
        let mut gs = GrayScott::new(32, 7);
        for _ in 0..1000 {
            gs.step();
        }
        // 检查 U 不越界（反应扩散应保持 U 在 [0, 1] 附近）。
        for row in &gs.u {
            for &cell in row {
                assert!((-0.1..=1.2).contains(&cell), "U 越界 {}", cell);
            }
        }
    }
}
