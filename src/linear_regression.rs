//! 线性回归：教科书级复刻（最小二乘）。
//!
//! 一元线性回归 y = w·x + b，两种解法：
//! - **最小二乘解析解**：w = Cov(x,y)/Var(x)，b = ȳ − w·x̄。
//! - **梯度下降**：最小化均方误差。

/// 最小二乘解析解：返回 (w, b)。
pub fn least_squares(x: &[f64], y: &[f64]) -> (f64, f64) {
    let n = x.len() as f64;
    let x_mean = x.iter().sum::<f64>() / n;
    let y_mean = y.iter().sum::<f64>() / n;
    let mut cov = 0.0;
    let mut var = 0.0;
    for (&xi, &yi) in x.iter().zip(y) {
        cov += (xi - x_mean) * (yi - y_mean);
        var += (xi - x_mean) * (xi - x_mean);
    }
    let w = cov / var;
    let b = y_mean - w * x_mean;
    (w, b)
}

/// 梯度下降线性回归：返回 (w, b)。
pub fn gradient_descent(x: &[f64], y: &[f64], lr: f64, epochs: usize) -> (f64, f64) {
    let mut w = 0.0;
    let mut b = 0.0;
    for _ in 0..epochs {
        let mut dw = 0.0;
        let mut db = 0.0;
        for (&xi, &yi) in x.iter().zip(y) {
            let pred = w * xi + b;
            let err = pred - yi;
            dw += err * xi;
            db += err;
        }
        w -= lr * dw / x.len() as f64;
        b -= lr * db / x.len() as f64;
    }
    (w, b)
}

/// 均方误差。
pub fn mse(w: f64, b: f64, x: &[f64], y: &[f64]) -> f64 {
    x.iter()
        .zip(y)
        .map(|(&xi, &yi)| (w * xi + b - yi).powi(2))
        .sum::<f64>()
        / x.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 生成带噪声的线性数据 y = 2x + 3 + 噪声。
    fn linear_data(n: usize, seed: u64) -> (Vec<f64>, Vec<f64>) {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut x = Vec::new();
        let mut y = Vec::new();
        for _ in 0..n {
            let xi = rng.gen_range(-5.0..5.0);
            x.push(xi);
            y.push(2.0 * xi + 3.0 + rng.gen_range(-0.5..0.5));
        }
        (x, y)
    }

    /// 解析解和梯度下降都逼近真实参数 (w=2, b=3)。
    #[test]
    fn linear_regression_recovers_parameters() {
        let (x, y) = linear_data(200, 42);
        let (w1, b1) = least_squares(&x, &y);
        let (w2, b2) = gradient_descent(&x, &y, 0.01, 2000);
        assert!((w1 - 2.0).abs() < 0.1, "解析解 w 应≈2，实际 {}", w1);
        assert!((b1 - 3.0).abs() < 0.2, "解析解 b 应≈3，实际 {}", b1);
        assert!((w2 - 2.0).abs() < 0.1, "梯度下降 w 应≈2，实际 {}", w2);
        assert!((b2 - 3.0).abs() < 0.2, "梯度下降 b 应≈3，实际 {}", b2);
    }

    /// 均方误差随梯度下降下降。
    #[test]
    fn gradient_descent_reduces_mse() {
        let (x, y) = linear_data(100, 7);
        let before = mse(0.0, 0.0, &x, &y);
        let (w, b) = gradient_descent(&x, &y, 0.01, 1000);
        let after = mse(w, b, &x, &y);
        assert!(after < before, "MSE 应下降：{} -> {}", before, after);
    }
}
