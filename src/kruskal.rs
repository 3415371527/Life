//! 最小生成树（Kruskal + 并查集）：教科书级复刻（图算法）。
//!
//! Kruskal：边按权重升序，用并查集（union-find）判断是否成环，
//! 不成环则加入 MST。并查集用路径压缩 + 按秩合并。

/// 并查集（union-find）。
#[derive(Debug, Clone)]
pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    /// 找根（路径压缩）。
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    /// 合并两个集合，返回是否真的合并了（原本不同集合）。
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        // 按秩合并。
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else if self.rank[ra] > self.rank[rb] {
            self.parent[rb] = ra;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] += 1;
        }
        true
    }
}

/// Kruskal 最小生成树：返回 (MST 边集, 总权重)。
pub fn kruskal(n: usize, edges: &[(usize, usize, f64)]) -> (Vec<(usize, usize, f64)>, f64) {
    let mut edges = edges.to_vec();
    edges.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    let mut uf = UnionFind::new(n);
    let mut mst = Vec::new();
    let mut total = 0.0;
    for e in edges {
        if uf.union(e.0, e.1) {
            total += e.2;
            mst.push(e);
        }
    }
    (mst, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 经典 4 节点图，MST 总权重 = 4。
    #[test]
    fn kruskal_finds_mst() {
        let edges = vec![
            (0, 1, 1.0),
            (0, 2, 4.0),
            (1, 2, 2.0),
            (1, 3, 5.0),
            (2, 3, 1.0),
        ];
        let (mst, total) = kruskal(4, &edges);
        assert_eq!(total, 4.0, "MST 总权重应=4，实际 {}", total);
        assert_eq!(mst.len(), 3, "MST 应有 n-1=3 条边");
    }

    /// 并查集：合并后 find 返回相同根，路径压缩有效。
    #[test]
    fn union_find_merges_and_finds() {
        let mut uf = UnionFind::new(5);
        assert!(uf.union(0, 1));
        assert!(uf.union(1, 2));
        assert!(!uf.union(0, 2), "已在同集合，合并应返回 false");
        assert_eq!(uf.find(0), uf.find(2), "0 和 2 应同根");
        assert_ne!(uf.find(0), uf.find(3), "0 和 3 应不同根");
    }
}
