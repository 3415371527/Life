//! 主成分分析（PCA）：教科书级复刻（降维）。
//!
//! 步骤：中心化 → 协方差矩阵 → 求最大特征向量（幂迭代）→ 投影。
//! 第一主成分是数据方差最大的方向。

/// 第一主成分（用幂迭代求协方差矩阵最大特征向量）。
pub fn first_principal_component(data: &[[f64; 2]]) -> [f64; 2] {
    let n = data.len() as f64;
    // 中心化。
    let mean = [
        data.iter().map(|p| p[0]).sum::<f64>() / n,
        data.iter().map(|p| p[1]).sum::<f64>() / n,
    ];
    // 协方差矩阵（2x2）。
    let mut cov = [[0.0; 2]; 2];
    for p in data {
        let dx = p[0] - mean[0];
        let dy = p[1] - mean[1];
        cov[0][0] += dx * dx;
        cov[0][1] += dx * dy;
        cov[1][0] += dx * dy;
        cov[1][1] += dy * dy;
    }
    for row in &mut cov {
        for v in row.iter_mut() {
            *v /= n;
        }
    }
    // 幂迭代：v ← A·v / |A·v|，收敛到最大特征向量。
    let mut v = [1.0, 1.0];
    for _ in 0..200 {
        let nv = [cov[0][0] * v[0] + cov[0][1] * v[1], cov[1][0] * v[0] + cov[1][1] * v[1]];
        let norm = (nv[0] * nv[0] + nv[1] * nv[1]).sqrt();
        if norm < 1e-12 {
            break;
        }
        v = [nv[0] / norm, nv[1] / norm];
    }
    v
}

/// 投影到第一主成分。
pub fn project(data: &[[f64; 2]], pc: [f64; 2]) -> Vec<f64> {
    data.iter().map(|p| p[0] * pc[0] + p[1] * pc[1]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 沿 (1,1) 方向分布的数据，第一主成分对齐 (1,1)/√2。
    #[test]
    fn pca_finds_direction_of_max_variance() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut data = Vec::new();
        for _ in 0..500 {
            let t = rng.gen_range(-3.0..3.0);
            let x = t + rng.gen_range(-0.2..0.2);
            let y = t + rng.gen_range(-0.2..0.2);
            data.push([x, y]);
        }
        let pc = first_principal_component(&data);
        let s = 2.0_f64.sqrt() / 2.0; // (1,1) 单位向量分量 ≈ 0.707。
        assert!(
            (pc[0].abs() - s).abs() < 0.1 && (pc[1].abs() - s).abs() < 0.1,
            "第一主成分应≈(1,1)/√2，实际 {:?}",
            pc
        );
    }

    /// 投影保留主要方差：投影后方差 > 任一单轴方差。
    #[test]
    fn projection_preserves_variance() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut data = Vec::new();
        for _ in 0..300 {
            let t = rng.gen_range(-2.0..2.0);
            data.push([t, t + rng.gen_range(-0.1..0.1)]);
        }
        let pc = first_principal_component(&data);
        let proj = project(&data, pc);
        let var = proj.iter().map(|v| v * v).sum::<f64>() / proj.len() as f64;
        let var_x = data.iter().map(|p| p[0] * p[0]).sum::<f64>() / data.len() as f64;
        assert!(var > var_x, "投影方差应 > 单轴方差");
    }
}
