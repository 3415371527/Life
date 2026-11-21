//! Dijkstra + A* 寻路：教科书级复刻（图搜索）。
//!
//! - **Dijkstra**：从源点到所有点的最短距离（贪心 + 松弛）。
//! - **A***：Dijkstra + 启发式 h(n)，f(n) = g(n) + h(n)，优先扩展最有希望节点。

/// Dijkstra：邻接表 `adj[u] = [(v, w)]`，返回源点到所有点的最短距离。
pub fn dijkstra(adj: &[Vec<(usize, f64)>], source: usize) -> Vec<f64> {
    let n = adj.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut visited = vec![false; n];
    dist[source] = 0.0;
    for _ in 0..n {
        // 找未访问的最小距离节点。
        let u = (0..n)
            .filter(|&i| !visited[i])
            .min_by(|&a, &b| dist[a].partial_cmp(&dist[b]).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap();
        if dist[u] == f64::INFINITY {
            break;
        }
        visited[u] = true;
        for (v, w) in adj[u].iter() {
            if dist[u] + *w < dist[*v] {
                dist[*v] = dist[u] + *w;
            }
        }
    }
    dist
}

/// A*：从 source 到 target 的最短路径（启发式 h 给每个节点到目标的估计距离）。
/// 返回路径节点序列（含两端）。
pub fn astar(
    adj: &[Vec<(usize, f64)>],
    source: usize,
    target: usize,
    heuristic: &[f64],
) -> Option<Vec<usize>> {
    let n = adj.len();
    let mut g = vec![f64::INFINITY; n];
    let mut came_from: Vec<Option<usize>> = vec![None; n];
    let mut closed = vec![false; n];
    g[source] = 0.0;
    let mut open = vec![source];

    loop {
        // 找 f = g + h 最小的 open 节点。
        if open.is_empty() {
            return None;
        }
        let mut best_idx = 0;
        let mut best_f = f64::INFINITY;
        for (i, &u) in open.iter().enumerate() {
            let f = g[u] + heuristic[u];
            if f < best_f {
                best_f = f;
                best_idx = i;
            }
        }
        let u = open.remove(best_idx);
        if u == target {
            // 回溯路径。
            let mut path = vec![u];
            let mut cur = u;
            while let Some(p) = came_from[cur] {
                path.push(p);
                cur = p;
            }
            path.reverse();
            return Some(path);
        }
        closed[u] = true;
        for (v, w) in adj[u].iter() {
            if closed[*v] {
                continue;
            }
            let tentative = g[u] + *w;
            if tentative < g[*v] {
                g[*v] = tentative;
                came_from[*v] = Some(u);
                if !open.contains(v) {
                    open.push(*v);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 简单图的最短距离。
    fn sample_graph() -> Vec<Vec<(usize, f64)>> {
        // 0-1-2-3 链 + 0-3 捷径。
        vec![
            vec![(1, 1.0), (3, 5.0)],
            vec![(0, 1.0), (2, 1.0)],
            vec![(1, 1.0), (3, 1.0)],
            vec![(2, 1.0), (0, 5.0)],
        ]
    }

    /// Dijkstra 返回正确最短距离。
    #[test]
    fn dijkstra_finds_shortest_distances() {
        let adj = sample_graph();
        let dist = dijkstra(&adj, 0);
        assert_eq!(dist[0], 0.0);
        assert_eq!(dist[1], 1.0);
        assert_eq!(dist[2], 2.0);
        assert_eq!(dist[3], 3.0); // 0-1-2-3 = 3，比 0-3=5 短。
    }

    /// A* 找到最短路径。
    #[test]
    fn astar_finds_path() {
        let adj = sample_graph();
        // 启发式：到目标 3 的估计距离（用 0 退化成 Dijkstra）。
        let h = vec![0.0; 4];
        let path = astar(&adj, 0, 3, &h).unwrap();
        assert_eq!(path, vec![0, 1, 2, 3], "A* 应找到 0-1-2-3 路径");
    }

    /// 不可达目标返回 None。
    #[test]
    fn astar_unreachable_returns_none() {
        let adj = vec![vec![], vec![]]; // 两个孤立节点。
        let h = vec![0.0; 2];
        assert!(astar(&adj, 0, 1, &h).is_none());
    }
}
