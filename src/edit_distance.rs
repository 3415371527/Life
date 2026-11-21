//! 编辑距离 + 最长公共子序列：教科书级复刻（动态规划）。
//!
//! - **Levenshtein 编辑距离**：两字符串最少插入/删除/替换次数。
//! - **最长公共子序列（LCS）**：两序列最长的公共子序列长度。

/// Levenshtein 编辑距离（字符级）。
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..=n {
        dp[i][0] = i;
    }
    for j in 0..=m {
        dp[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[n][m]
}

/// 最长公共子序列长度。
pub fn lcs(a: &[i32], b: &[i32]) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }
    dp[n][m]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 经典例子：kitten → sitting 距离 3。
    #[test]
    fn edit_distance_classic_example() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
    }

    /// 相同字符串距离 0。
    #[test]
    fn edit_distance_identical_is_zero() {
        assert_eq!(edit_distance("hello", "hello"), 0);
        assert_eq!(edit_distance("", ""), 0);
    }

    /// LCS 经典例子。
    #[test]
    fn lcs_classic_example() {
        // ABCBDAB vs BDCAB → LCS 长度 4（BCAB 或 BDAB）。
        assert_eq!(lcs(&[1, 2, 3, 2, 4, 1, 2], &[2, 4, 3, 1, 2]), 4);
    }

    /// LCS 无公共 = 0，完全相等 = 长度。
    #[test]
    fn lcs_edge_cases() {
        assert_eq!(lcs(&[1, 2, 3], &[4, 5, 6]), 0);
        assert_eq!(lcs(&[1, 2, 3], &[1, 2, 3]), 3);
    }
}
