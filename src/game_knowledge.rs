//! 游戏常识（game_knowledge）：Minecraft 的确定性「常识」——危险/食物/危险方块表。
//!
//! 对应 codex 命题B：「minecraft-data（Node 侧事实源）+ 一张手写危险表就够闭环，零 LLM」。
//! 本模块是 Rust 侧的「常识」表：确定性、可审计、可测试，不碰 LLM、不碰网络。
//! - 敌对生物表（威胁识别）
//! - 可食物品表（饱食点，高→优先）
//! - 危险方块表（接触即危险）

/// 敌对生物（威胁）。
pub const HOSTILE_MOBS: &[&str] = &[
    "zombie", "skeleton", "spider", "creeper", "witch", "zombified_piglin",
    "drowned", "husk", "stray", "slime", "phantom", "enderman", "cave_spider",
    "blaze", "ghast", "hoglin", "zoglin", "warden",
];

/// 可食物品（饱食点，1.20.1 食物值）。
pub const EDIBLE_ITEMS: &[(&str, f64)] = &[
    ("cooked_beef", 8.0), ("cooked_porkchop", 8.0), ("golden_carrot", 6.0),
    ("cooked_chicken", 6.0), ("cooked_mutton", 6.0), ("cooked_salmon", 6.0),
    ("cooked_rabbit", 5.0), ("bread", 5.0), ("baked_potato", 5.0), ("cooked_cod", 5.0),
    ("apple", 4.0), ("rotten_flesh", 4.0),
    ("beef", 3.0), ("porkchop", 3.0), ("rabbit", 3.0), ("carrot", 3.0),
    ("chicken", 2.0), ("mutton", 2.0), ("cod", 2.0), ("salmon", 2.0), ("melon_slice", 2.0),
];

/// 危险方块（接触即危险）。
pub const DANGEROUS_BLOCKS: &[&str] = &[
    "lava", "fire", "cactus", "sweet_berry_bush", "magma_block",
];

/// 是否敌对生物。
pub fn is_hostile(name: &str) -> bool {
    HOSTILE_MOBS.contains(&name)
}

/// 是否可吃 + 饱食点（None = 不可吃）。
pub fn food_value(name: &str) -> Option<f64> {
    EDIBLE_ITEMS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// 是否危险方块。
pub fn is_dangerous_block(name: &str) -> bool {
    DANGEROUS_BLOCKS.contains(&name)
}

/// 从一堆物品名里挑「饱食点最高」的（常识：饿时优先吃好的）。
pub fn best_food<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    names
        .into_iter()
        .filter_map(|n| food_value(n).map(|v| (n, v)))
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(n, _)| n)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 常识：敌对识别。
    #[test]
    fn knows_hostile_mobs() {
        assert!(is_hostile("zombie"));
        assert!(is_hostile("creeper"));
        assert!(!is_hostile("pig"));
        assert!(!is_hostile("cow"));
    }

    /// 常识：食物识别 + 饱食点。
    #[test]
    fn knows_food_values() {
        assert_eq!(food_value("cooked_beef"), Some(8.0));
        assert_eq!(food_value("porkchop"), Some(3.0));
        assert_eq!(food_value("stone"), None);
    }

    /// 常识：危险方块。
    #[test]
    fn knows_dangerous_blocks() {
        assert!(is_dangerous_block("lava"));
        assert!(!is_dangerous_block("stone"));
    }

    /// 常识：饿时优先吃饱食点高的。
    #[test]
    fn picks_best_food() {
        assert_eq!(best_food(["porkchop", "cooked_beef", "apple"]), Some("cooked_beef"));
        assert_eq!(best_food(["stone"]), None);
    }
}
