//! L-system（Lindenmayer 系统）：教科书级复刻（分形/植物生长模型）。
//!
//! 字符串重写：从公理（axiom）出发，按规则迭代替换符号，生成分形结构。
//! 海龟解释：把符号串解释为绘图指令（F=前进，+=左转，−=右转）。

use std::collections::HashMap;

/// L-system 字符串重写：迭代 `iterations` 次。
pub fn rewrite(axiom: &str, rules: &HashMap<char, &str>, iterations: usize) -> String {
    let mut s = axiom.to_string();
    for _ in 0..iterations {
        let mut next = String::new();
        for c in s.chars() {
            match rules.get(&c) {
                Some(repl) => next.push_str(repl),
                None => next.push(c),
            }
        }
        s = next;
    }
    s
}

/// 海龟解释：返回线段列表（每段 [[起点], [终点]]）。角度单位：度。
pub fn turtle_interpret(s: &str, angle_deg: f64, step: f64) -> Vec<[[f64; 2]; 2]> {
    let angle: f64 = angle_deg.to_radians();
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let mut heading: f64 = 0.0; // 弧度，0 = 朝右。
    let mut segments = Vec::new();
    for c in s.chars() {
        match c {
            'F' | 'G' | 'A' | 'B' => {
                let nx = x + heading.cos() * step;
                let ny = y + heading.sin() * step;
                segments.push([[x, y], [nx, ny]]);
                x = nx;
                y = ny;
            }
            '+' => heading += angle,
            '-' => heading -= angle,
            _ => {}
        }
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Koch 雪花：每代 F 数量 ×4。
    #[test]
    fn koch_snowflake_grows() {
        let rules = HashMap::from([('F', "F+F--F+F")]);
        let s = rewrite("F", &rules, 3);
        let f_count = s.chars().filter(|&c| c == 'F').count();
        assert_eq!(f_count, 4usize.pow(3), "3 代后 F 数量应为 4^3=64");
    }

    /// Koch 第一代：F+F--F+F 解释为 4 条线段。
    #[test]
    fn koch_first_iteration_has_four_segments() {
        let rules = HashMap::from([('F', "F+F--F+F")]);
        let s = rewrite("F", &rules, 1);
        let segments = turtle_interpret(&s, 60.0, 1.0);
        assert_eq!(segments.len(), 4, "第一代 Koch 应有 4 段");
    }

    /// 海龟转向：+/- 改变方向，闭合结构回到起点附近（正方形）。
    #[test]
    fn turtle_turns_change_heading() {
        // 正方形：F+F+F+F（90° 转向）。
        let segments = turtle_interpret("F+F+F+F", 90.0, 1.0);
        assert_eq!(segments.len(), 4);
        // 回到起点（浮点误差内）。
        let end = segments.last().unwrap()[1];
        assert!((end[0] - 0.0).abs() < 1e-9 && (end[1] - 0.0).abs() < 1e-9, "应回到起点");
    }
}
