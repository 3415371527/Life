//! K 近邻（KNN）：教科书级复刻（最简分类器）。
//!
//! 对查询点，找训练集中距离最近的 K 个点，多数投票分类。无需训练（惰性学习）。

/// KNN 分类：返回预测标签（true/false）。
pub fn knn_classify(train: &[([f64; 2], bool)], query: &[f64; 2], k: usize) -> bool {
    // 距离排序，取前 k 个。
    let mut dists: Vec<(f64, bool)> = train
        .iter()
        .map(|(x, y)| {
            let d = ((x[0] - query[0]).powi(2) + (x[1] - query[1]).powi(2)).sqrt();
            (d, *y)
        })
        .collect();
    dists.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let pos = dists[..k].iter().filter(|(_, y)| *y).count();
    pos * 2 >= k
}

/// 准确率。
pub fn accuracy(train: &[([f64; 2], bool)], test: &[([f64; 2], bool)], k: usize) -> f64 {
    let correct = test
        .iter()
        .filter(|(x, y)| knn_classify(train, x, k) == *y)
        .count();
    correct as f64 / test.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 两个高斯簇，KNN 分类准确率 > 90%。
    #[test]
    fn knn_classifies_two_clusters() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut train = Vec::new();
        let mut test = Vec::new();
        for _ in 0..100 {
            let x = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)];
            train.push((x, false));
        }
        for _ in 0..100 {
            let x = [rng.gen_range(4.0..6.0), rng.gen_range(4.0..6.0)];
            train.push((x, true));
        }
        for _ in 0..50 {
            let x = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)];
            test.push((x, false));
            let y = [rng.gen_range(4.0..6.0), rng.gen_range(4.0..6.0)];
            test.push((y, true));
        }
        let acc = accuracy(&train, &test, 5);
        assert!(acc > 0.9, "KNN 应分类两簇，准确率 {}", acc);
    }

    /// 单点预测：查询点靠近某个簇，预测该簇标签。
    #[test]
    fn knn_single_query() {
        let train = vec![
            ([0.0, 0.0], false),
            ([0.1, 0.1], false),
            ([0.2, 0.0], false),
            ([5.0, 5.0], true),
            ([5.1, 5.1], true),
        ];
        assert!(!knn_classify(&train, &[0.05, 0.05], 3), "靠近 (0,0) 簇应预测 false");
        assert!(knn_classify(&train, &[5.05, 5.05], 3), "靠近 (5,5) 簇应预测 true");
    }
}
