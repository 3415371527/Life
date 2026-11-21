//! PID 控制器：教科书级复刻（控制理论）。
//!
//! 输出 `u = Kp·e + Ki·∫e dt + Kd·de/dt`。比例项响应快但可能有稳态误差，
//! 积分项消除稳态误差，微分项抑制超调。

/// PID 控制器。
#[derive(Debug, Clone, PartialEq)]
pub struct PidController {
    kp: f64,
    ki: f64,
    kd: f64,
    integral: f64,
    prev_error: f64,
}

impl PidController {
    pub fn new(kp: f64, ki: f64, kd: f64) -> Self {
        Self {
            kp,
            ki,
            kd,
            integral: 0.0,
            prev_error: 0.0,
        }
    }

    /// 一步：给定误差，输出控制量。
    pub fn step(&mut self, error: f64, dt: f64) -> f64 {
        self.integral += error * dt;
        let derivative = if dt > 0.0 {
            (error - self.prev_error) / dt
        } else {
            0.0
        };
        self.prev_error = error;
        self.kp * error + self.ki * self.integral + self.kd * derivative
    }

    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.prev_error = 0.0;
    }
}

/// 一阶被控系统：x(t+1) = x(t) + (u + disturbance)·dt。
pub fn run_system(
    pid: &mut PidController,
    setpoint: f64,
    disturbance: f64,
    dt: f64,
    steps: usize,
) -> f64 {
    let mut x = 0.0;
    for _ in 0..steps {
        let error = setpoint - x;
        let u = pid.step(error, dt);
        x += (u + disturbance) * dt;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PID（无扰动）收敛到设定点。
    #[test]
    fn pid_converges_to_setpoint() {
        let mut pid = PidController::new(2.0, 0.5, 0.1);
        let x = run_system(&mut pid, 10.0, 0.0, 0.01, 2000);
        assert!(
            (x - 10.0).abs() < 0.1,
            "PID 应收敛到设定点 10，实际 {}",
            x
        );
    }

    /// 积分项消除稳态误差：带恒定扰动时，PI 稳态误差 << 纯 P 稳态误差。
    #[test]
    fn integral_eliminates_steady_state_error() {
        let disturbance = 2.0; // 恒定扰动。
        // 纯 P（ki=0）：稳态误差 = disturbance/kp = 2/2 = 1。
        let mut p_only = PidController::new(2.0, 0.0, 0.0);
        let x_p = run_system(&mut p_only, 10.0, disturbance, 0.01, 3000);
        // PI：积分消除稳态误差。
        let mut pi = PidController::new(2.0, 1.0, 0.0);
        let x_pi = run_system(&mut pi, 10.0, disturbance, 0.01, 3000);

        let err_p = (x_p - 10.0).abs();
        let err_pi = (x_pi - 10.0).abs();
        assert!(
            err_pi < err_p * 0.1,
            "积分应显著消除稳态误差：P 误差 {} vs PI 误差 {}",
            err_p,
            err_pi
        );
        assert!(err_p > 0.5, "纯 P 应有明显稳态误差（实际 {}）", err_p);
    }
}
