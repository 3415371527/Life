//! 蚁群优化（ACO）：教科书级复刻（Dorigo 1992），求解 TSP（旅行商问题）。
//!
//! 信息素 + 启发式（1/距离）引导蚂蚁构建路径，信息素蒸发 + 按路径质量沉积。
//! 蚂蚁按概率 `p(j|i) ∝ τ[i][j]^α · η[i][j]^β` 选下一城市。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// 蚁群优化求解 TSP：返回（最优路径，长度）。
pub fn aco_tsp(
    cities: &[[f64; 2]],
    n_ants: usize,
    iterations: usize,
    alpha: f64,
    beta: f64,
    rho: f64,
    seed: u64,
) -> (Vec<usize>, f64) {
    let n = cities.len();
    let mut rng = StdRng::seed_from_u64(seed);

    // 距离矩阵。
    let mut dist = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let dx = cities[i][0] - cities[j][0];
            let dy = cities[i][1] - cities[j][1];
            dist[i][j] = (dx * dx + dy * dy).sqrt();
        }
    }
    // 启发式 η = 1/d。
    let eta: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i != j { 1.0 / dist[i][j] } else { 0.0 })
                .collect()
        })
        .collect();
    // 信息素矩阵（初始均匀）。
    let mut tau = vec![vec![1.0; n]; n];

    let mut best_tour = (0..n).collect::<Vec<_>>();
    let mut best_len = tour_length(&best_tour, &dist);

    for _ in 0..iterations {
        // 每只蚂蚁构建路径。
        for _ in 0..n_ants {
            let tour = build_tour(&tau, &eta, alpha, beta, &mut rng);
            let len = tour_length(&tour, &dist);
            if len < best_len {
                best_len = len;
                best_tour = tour.clone();
            }
            // 信息素沉积。
            let deposit = 100.0 / len;
            for w in 0..n {
                let a = tour[w];
                let b = tour[(w + 1) % n];
                tau[a][b] += deposit;
                tau[b][a] += deposit;
            }
        }
        // 信息素蒸发。
        for row in &mut tau {
            for v in row.iter_mut() {
                *v *= 1.0 - rho;
            }
        }
    }
    (best_tour, best_len)
}

/// 一只蚂蚁按信息素+启发式构建路径。
fn build_tour(
    tau: &[Vec<f64>],
    eta: &[Vec<f64>],
    alpha: f64,
    beta: f64,
    rng: &mut impl Rng,
) -> Vec<usize> {
    let n = tau.len();
    let start = rng.gen_range(0..n);
    let mut unvisited: Vec<usize> = (0..n).filter(|&i| i != start).collect();
    let mut tour = vec![start];
    let mut cur = start;
    while !unvisited.is_empty() {
        // 计算选择概率。
        let weights: Vec<f64> = unvisited
            .iter()
            .map(|&j| tau[cur][j].powf(alpha) * eta[cur][j].powf(beta))
            .collect();
        let sum: f64 = weights.iter().sum();
        let mut u: f64 = rng.gen_range(0.0..sum.max(1e-9));
        let mut chosen = unvisited.len() - 1;
        for (k, w) in weights.iter().enumerate() {
            u -= w;
            if u <= 0.0 {
                chosen = k;
                break;
            }
        }
        cur = unvisited.remove(chosen);
        tour.push(cur);
    }
    tour
}

/// 路径总长度（闭合回路）。
pub fn tour_length(tour: &[usize], dist: &[Vec<f64>]) -> f64 {
    let n = tour.len();
    let mut len = 0.0;
    for i in 0..n {
        len += dist[tour[i]][tour[(i + 1) % n]];
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5 城市环：ACO 找到接近最优（环长）的路径。
    #[test]
    fn aco_finds_short_tour() {
        // 5 城市在单位圆上。
        let cities: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let a = 2.0 * std::f64::consts::PI * i as f64 / 5.0;
                [a.cos(), a.sin()]
            })
            .collect();
        let (_tour, len) = aco_tsp(&cities, 20, 200, 1.0, 2.0, 0.1, 42);
        // 最优（沿圆环）≈ 5 * 2*sin(π/5) ≈ 5.88。
        let optimal = 5.0 * 2.0 * (std::f64::consts::PI / 5.0).sin();
        assert!(
            len < optimal * 1.2,
            "ACO 应接近最优环（{}），实际 {}",
            optimal,
            len
        );
    }

    /// ACO 优于随机路径。
    #[test]
    fn aco_beats_random_tour() {
        let cities: Vec<[f64; 2]> = vec![
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
            [2.0, 0.5],
            [0.5, 2.0],
        ];
        let mut dist = vec![vec![0.0; 6]; 6];
        for i in 0..6 {
            for j in 0..6 {
                let dx = cities[i][0] - cities[j][0];
                let dy = cities[i][1] - cities[j][1];
                dist[i][j] = (dx * dx + dy * dy).sqrt();
            }
        }
        // 随机路径平均长度（随机排列）。
        let mut rng = StdRng::seed_from_u64(1);
        let mut random_total = 0.0;
        for _ in 0..100 {
            let mut tour: Vec<usize> = (0..6).collect();
            for i in (1..tour.len()).rev() {
                let j = rng.gen_range(0..=i);
                tour.swap(i, j);
            }
            random_total += tour_length(&tour, &dist);
        }
        let random_avg = random_total / 100.0;

        let (_tour, len) = aco_tsp(&cities, 30, 300, 1.0, 2.0, 0.1, 7);
        assert!(len < random_avg, "ACO 应优于随机：{} vs 随机 {}", len, random_avg);
    }
}
