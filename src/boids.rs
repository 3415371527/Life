//! Boids 群集（flocking）：教科书级复刻（Reynolds 1987 的涌现行为）。
//!
//! 三条简单局部规则产生群集：分离（避开邻居）、对齐（跟邻居速度一致）、聚合（靠近邻居质心）。
//! 从随机状态涌现出"一群鸟"的集体运动。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 一个 boid。
#[derive(Debug, Clone, PartialEq)]
pub struct Boid {
    pub position: [f64; 2],
    pub velocity: [f64; 2],
}

/// 初始化 n 个 boid（随机位置 + 随机速度）。
pub fn init(n: usize, seed: u64) -> Vec<Boid> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| Boid {
            position: [rng.gen_range(-50.0..50.0), rng.gen_range(-50.0..50.0)],
            velocity: [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)],
        })
        .collect()
}

/// 一步群集（分离 + 对齐 + 聚合）。
pub fn step(boids: &mut Vec<Boid>, radius: f64, sep_weight: f64, align_weight: f64, coh_weight: f64) {
    let n = boids.len();
    let positions: Vec<[f64; 2]> = boids.iter().map(|b| b.position).collect();
    let velocities: Vec<[f64; 2]> = boids.iter().map(|b| b.velocity).collect();

    let mut forces = vec![[0.0, 0.0]; n];
    for i in 0..n {
        let mut sep = [0.0, 0.0];
        let mut align = [0.0, 0.0];
        let mut coh = [0.0, 0.0];
        let mut neighbors = 0;
        for j in 0..n {
            if i == j {
                continue;
            }
            let dx = positions[i][0] - positions[j][0];
            let dy = positions[i][1] - positions[j][1];
            let d = (dx * dx + dy * dy).sqrt();
            if d < radius {
                neighbors += 1;
                // 分离：远离太近邻居。
                if d > 1e-6 {
                    sep[0] += dx / (d * d);
                    sep[1] += dy / (d * d);
                }
                align[0] += velocities[j][0];
                align[1] += velocities[j][1];
                coh[0] += positions[j][0];
                coh[1] += positions[j][1];
            }
        }
        if neighbors > 0 {
            align[0] /= neighbors as f64;
            align[1] /= neighbors as f64;
            coh[0] = coh[0] / neighbors as f64 - positions[i][0];
            coh[1] = coh[1] / neighbors as f64 - positions[i][1];
        }
        forces[i] = [
            sep_weight * sep[0] + align_weight * align[0] + coh_weight * coh[0],
            sep_weight * sep[1] + align_weight * align[1] + coh_weight * coh[1],
        ];
    }
    // 更新速度 + 位置。
    for i in 0..n {
        boids[i].velocity[0] += forces[i][0];
        boids[i].velocity[1] += forces[i][1];
        // 限速。
        let speed = (boids[i].velocity[0].powi(2) + boids[i].velocity[1].powi(2)).sqrt();
        if speed > 2.0 {
            boids[i].velocity[0] *= 2.0 / speed;
            boids[i].velocity[1] *= 2.0 / speed;
        }
        boids[i].position[0] += boids[i].velocity[0];
        boids[i].position[1] += boids[i].velocity[1];
    }
}

/// 对齐度：平均速度模 / 平均个体速度模（1 = 完全对齐）。
pub fn alignment(boids: &[Boid]) -> f64 {
    let n = boids.len() as f64;
    let avg = boids.iter().fold([0.0, 0.0], |acc, b| {
        [acc[0] + b.velocity[0], acc[1] + b.velocity[1]]
    });
    let avg = [avg[0] / n, avg[1] / n];
    let avg_speed = (avg[0].powi(2) + avg[1].powi(2)).sqrt();
    let mean_speed = boids
        .iter()
        .map(|b| (b.velocity[0].powi(2) + b.velocity[1].powi(2)).sqrt())
        .sum::<f64>()
        / n;
    if mean_speed < 1e-6 {
        0.0
    } else {
        avg_speed / mean_speed
    }
}

/// 位置方差（聚合度）。
pub fn position_spread(boids: &[Boid]) -> f64 {
    let n = boids.len() as f64;
    let mean = boids.iter().fold([0.0, 0.0], |acc, b| {
        [acc[0] + b.position[0], acc[1] + b.position[1]]
    });
    let mean = [mean[0] / n, mean[1] / n];
    boids
        .iter()
        .map(|b| (b.position[0] - mean[0]).powi(2) + (b.position[1] - mean[1]).powi(2))
        .sum::<f64>()
        / n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 群集涌现：跑 N 步后，速度对齐度上升。
    #[test]
    fn boids_flock_aligns_velocity() {
        let mut boids = init(60, 42);
        let before = alignment(&boids);
        for _ in 0..200 {
            step(&mut boids, 20.0, 0.05, 0.1, 0.01);
        }
        let after = alignment(&boids);
        assert!(
            after > before,
            "群集应对齐速度：{} -> {}",
            before,
            after
        );
    }

    /// 群集聚合：位置分散度减小（聚集成群）。
    #[test]
    fn boids_flock_coheres() {
        let mut boids = init(60, 7);
        let before = position_spread(&boids);
        for _ in 0..300 {
            step(&mut boids, 30.0, 0.03, 0.05, 0.05);
        }
        let after = position_spread(&boids);
        assert!(after < before, "群集应聚合：{} -> {}", before, after);
    }
}
