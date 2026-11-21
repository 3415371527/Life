//! 决策树（ID3 / CART 风格）：教科书级复刻（Quinlan 1986）。
//!
//! 用**信息增益**（熵减少）选分裂特征和阈值，递归建树，直到节点纯或达深度上限。
//! 决策树学到的是轴对齐的划分边界。

/// 决策树节点。
#[derive(Debug, Clone, PartialEq)]
pub enum TreeNode {
    /// 叶节点：预测标签。
    Leaf(bool),
    /// 分裂节点：特征 `feature` < `threshold` 走左，否则走右。
    Split {
        feature: usize,
        threshold: f64,
        left: Box<TreeNode>,
        right: Box<TreeNode>,
    },
}

/// 用信息增益递归建树。
pub fn build_tree(data: &[([f64; 2], bool)], depth: usize, max_depth: usize) -> TreeNode {
    // 终止条件：纯节点或达深度上限。
    let all_pos = data.iter().all(|(_, y)| *y);
    let all_neg = data.iter().all(|(_, y)| !*y);
    if all_pos || all_neg || depth >= max_depth || data.is_empty() {
        let pos = data.iter().filter(|(_, y)| *y).count();
        return TreeNode::Leaf(pos * 2 >= data.len());
    }

    // 找信息增益最大的 (feature, threshold)。
    let (best_feature, best_threshold) = best_split(data);
    let (left, right): (Vec<_>, Vec<_>) = data
        .iter()
        .partition(|(x, _)| x[best_feature] < best_threshold);

    TreeNode::Split {
        feature: best_feature,
        threshold: best_threshold,
        left: Box::new(build_tree(&left, depth + 1, max_depth)),
        right: Box::new(build_tree(&right, depth + 1, max_depth)),
    }
}

/// 找信息增益最大的分裂。
fn best_split(data: &[([f64; 2], bool)]) -> (usize, f64) {
    let parent_labels: Vec<bool> = data.iter().map(|(_, y)| *y).collect();
    let parent_entropy = entropy(&parent_labels);
    let mut best_gain = f64::NEG_INFINITY;
    let mut best = (0, 0.0);
    for feature in 0..2 {
        // 候选阈值：该特征所有值的排序中点。
        let mut values: Vec<f64> = data.iter().map(|(x, _)| x[feature]).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..values.len() - 1 {
            let threshold = (values[i] + values[i + 1]) / 2.0;
            let left: Vec<bool> = data
                .iter()
                .filter(|(x, _)| x[feature] < threshold)
                .map(|(_, y)| *y)
                .collect();
            let right: Vec<bool> = data
                .iter()
                .filter(|(x, _)| x[feature] >= threshold)
                .map(|(_, y)| *y)
                .collect();
            if left.is_empty() || right.is_empty() {
                continue;
            }
            let gain = parent_entropy
                - (left.len() as f64 / data.len() as f64) * entropy(&left)
                - (right.len() as f64 / data.len() as f64) * entropy(&right);
            if gain > best_gain {
                best_gain = gain;
                best = (feature, threshold);
            }
        }
    }
    best
}

fn entropy(labels: &[bool]) -> f64 {
    if labels.is_empty() {
        return 0.0;
    }
    let p = labels.iter().filter(|&&y| y).count() as f64 / labels.len() as f64;
    if p == 0.0 || p == 1.0 {
        return 0.0;
    }
    -p * p.log2() - (1.0 - p) * (1.0 - p).log2()
}

/// 预测。
pub fn predict(tree: &TreeNode, x: &[f64; 2]) -> bool {
    match tree {
        TreeNode::Leaf(y) => *y,
        TreeNode::Split {
            feature,
            threshold,
            left,
            right,
        } => {
            if x[*feature] < *threshold {
                predict(left, x)
            } else {
                predict(right, x)
            }
        }
    }
}

/// 准确率。
pub fn accuracy(tree: &TreeNode, data: &[([f64; 2], bool)]) -> f64 {
    let correct = data.iter().filter(|(x, y)| predict(tree, x) == *y).count();
    correct as f64 / data.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 两个分开的簇，决策树学到分裂，准确率 > 90%。
    #[test]
    fn decision_tree_classifies_two_clusters() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut data = Vec::new();
        for _ in 0..100 {
            let x = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)];
            data.push((x, false));
        }
        for _ in 0..100 {
            let x = [rng.gen_range(4.0..6.0), rng.gen_range(4.0..6.0)];
            data.push((x, true));
        }
        let tree = build_tree(&data, 0, 10);
        let acc = accuracy(&tree, &data);
        assert!(acc > 0.9, "决策树应分类两簇，准确率 {}", acc);
    }

    /// 深度上限：过深易过拟合，但浅树也能学到粗划分。
    #[test]
    fn decision_tree_depth_limits_complexity() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut data = Vec::new();
        for _ in 0..80 {
            let x = [rng.gen_range(-2.0..2.0), rng.gen_range(-2.0..2.0)];
            data.push((x, false));
        }
        for _ in 0..80 {
            let x = [rng.gen_range(3.0..7.0), rng.gen_range(3.0..7.0)];
            data.push((x, true));
        }
        // 深度 1（单次分裂）已经能分开。
        let tree = build_tree(&data, 0, 1);
        let acc = accuracy(&tree, &data);
        assert!(acc > 0.85, "单次分裂应已分得不错，准确率 {}", acc);
    }
}
