//! 元胞自动机：Conway 生命游戏（Game of Life）。
//!
//! 教科书级复刻（Conway 1970）：二维网格，规则 B3/S23——
//! 活细胞邻居 2 或 3 存活，否则死；死细胞邻居恰好 3 出生。
//! 这是"生命"最经典的涌现模型：从简单局部规则涌现出复杂行为（滑翔机、静态结构）。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Conway 生命游戏（二维网格，死边界）。
#[derive(Debug, Clone, PartialEq)]
pub struct GameOfLife {
    grid: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl GameOfLife {
    /// 从种子随机初始化（约 30% 活细胞）。
    pub fn random(width: usize, height: usize, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let grid = (0..height)
            .map(|_| (0..width).map(|_| rng.gen_bool(0.3)).collect())
            .collect();
        Self {
            grid,
            width,
            height,
        }
    }

    /// 从显式活细胞坐标集合构造。
    pub fn from_cells(width: usize, height: usize, cells: &[(usize, usize)]) -> Self {
        let mut grid = vec![vec![false; width]; height];
        for &(x, y) in cells {
            grid[y][x] = true;
        }
        Self {
            grid,
            width,
            height,
        }
    }

    pub fn is_alive(&self, x: usize, y: usize) -> bool {
        self.grid[y][x]
    }

    /// 活细胞总数。
    pub fn population(&self) -> usize {
        self.grid.iter().flatten().filter(|&&c| c).count()
    }

    /// 邻居数（8 邻域，死边界）。
    fn neighbors(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.width && (ny as usize) < self.height {
                    if self.grid[ny as usize][nx as usize] {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    /// 一步：应用 B3/S23 规则。
    pub fn step(&mut self) {
        let mut next = vec![vec![false; self.width]; self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                let n = self.neighbors(x, y);
                next[y][x] = match (self.grid[y][x], n) {
                    (true, 2) | (true, 3) => true,
                    (false, 3) => true,
                    _ => false,
                };
            }
        }
        self.grid = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 静态结构：block（2x2 方块）保持不变。
    #[test]
    fn block_is_stable() {
        let mut gol = GameOfLife::from_cells(5, 5, &[(1, 1), (2, 1), (1, 2), (2, 2)]);
        let before = gol.population();
        for _ in 0..10 {
            gol.step();
        }
        assert_eq!(gol.population(), before, "block 应保持 4 个活细胞");
        assert!(gol.is_alive(1, 1) && gol.is_alive(2, 2), "block 结构应不变");
    }

    /// 振荡子：blinker（3 连横线）在横/竖之间振荡。
    #[test]
    fn blinker_oscillates() {
        let mut gol = GameOfLife::from_cells(5, 5, &[(1, 2), (2, 2), (3, 2)]);
        gol.step();
        // 一步后变竖线。
        assert!(gol.is_alive(2, 1) && gol.is_alive(2, 2) && gol.is_alive(2, 3));
        gol.step();
        // 两步后回横线。
        assert!(gol.is_alive(1, 2) && gol.is_alive(2, 2) && gol.is_alive(3, 2));
    }

    /// 滑翔机：4 步后平移一格（右下）。
    #[test]
    fn glider_moves() {
        // 标准滑翔机。
        let mut gol = GameOfLife::from_cells(
            10,
            10,
            &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)],
        );
        for _ in 0..4 {
            gol.step();
        }
        // 4 步后滑翔机整体右下移一格。
        assert!(gol.is_alive(2, 1), "滑翔机应向右下移动");
        assert!(gol.is_alive(3, 2));
        assert!(gol.is_alive(1, 3) && gol.is_alive(2, 3) && gol.is_alive(3, 3));
    }
}
