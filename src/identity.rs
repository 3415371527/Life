//! 跨身体身份命名空间（codex 审计缺口 2）：所有身体的 `stimulus_id` 用同一套语义空间。
//!
//! 2D 身体（observatory 的 `ObjKind::stimulus_id`）和 Minecraft 身体（her.js 的 `currentStimulusId`）
//! 都引用这里的常量，保证「同一个脑 = 同一个身份」——一个身体学到的身份联想，另一个身体
//! 在相同语义下读得到，不会因为两套 id 各自为政而变成只共享传输层。

/// 无特定刺激（没碰到任何东西）。
pub const NONE: u32 = 0;
/// 食物（吃 → 饱）。
pub const FOOD: u32 = 1;
/// 水（喝 → 解渴）。
pub const WATER: u32 = 2;
/// 石头（推，无生存后果）。
pub const ROCK: u32 = 3;
/// 树（遮风/暖）。
pub const TREE: u32 = 4;
/// 光（暖）。
pub const LIGHT: u32 = 5;
/// 荆棘（割伤 → 危险，学成 Avoid）。
pub const THORN: u32 = 6;
/// 敌对生物（Minecraft 的危险刺激）。
pub const HOSTILE: u32 = 100;
