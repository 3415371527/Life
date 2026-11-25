//! Minecraft 情感反射桥（minecraft_mind）：把情绪（效价/唤醒/恐惧）+ 性格（风险厌恶/好奇）
//! + 本能（威胁→逃）映射成 Minecraft 身体可执行的「目标/动作倾向」。
//!
//! 诚实口径（codex 命题2 裁决）：本模块是**无状态情感反射 + 性格塑形**，不是完整 FEP 心智——
//! 它用 `mind` 的阈值常量（`RECOVER_VALENCE_FLOOR`/`HOMEOSTASIS_HYSTERESIS_HIGH`）做目标映射，
//! 但不建 `Mind` 实例、不跑 `derive_goal`/`act_by_free_energy`。完整 FEP 心智（持有 Mind 状态）
//! 是后续阶段；本阶段只落地「情绪/性格/审美挂钩」这一条（codex 命题C 映射表的最小可测版）。
//!
//! - 无状态服务：`decide(Observation) -> Response`，每次决策帧调一次。
//! - 输入 `Observation` 是语义感知（自身状态 + 需求 + 威胁 + 性格），不是像素、不碰 LLM。
//! - 输出 `Response` 是数值（效价/唤醒/好奇/恐惧）+ 目标（驱动通用原语），不是情绪标签。

use serde_json::{json, Value};

use crate::associative::{Associative, Orientation};
use crate::game_knowledge::best_food;
use crate::mind::{HOMEOSTASIS_HYSTERESIS_HIGH, RECOVER_VALENCE_FLOOR};

/// 默认性格（风险厌恶）：1.0 = 适中谨慎。
pub const DEFAULT_RISK_AVERSION: f64 = 1.0;

/// 语义感知（Node 侧 mineflayer 状态 → 结构化视野，非像素）。
#[derive(Debug, Clone)]
pub struct Observation {
    /// 血量 0..20。
    pub health: f64,
    /// 饱食 0..20。
    pub food: f64,
    /// 渴 0..1。
    pub thirst: f64,
    /// 冷 0..1。
    pub cold: f64,
    /// 是否夜晚。
    pub is_night: bool,
    /// 最近敌对怪距离（None = 附近无威胁）。
    pub threat_distance: Option<f64>,
    /// 背包里是否有可吃的。
    pub has_food: bool,
    /// 附近有掉落物（item 实体，可捡）。
    pub has_drops: bool,
    /// 附近有原木（可砍）。
    pub has_log: bool,
    /// 附近有成熟作物（可收）。
    pub has_crop: bool,
    /// 附近有羊（可剪毛）。
    pub has_sheep: bool,
    /// 附近有牛（可挤奶）。
    pub has_cow: bool,
    /// 背包里可食物品的名称（供「常识」选最好吃的）。
    pub food_names: Vec<String>,
    /// 性格（风险厌恶，越大越谨慎）。由调用方传入，后续从 alaya/aesthetics 继承演化。
    pub risk_aversion: f64,
    /// 当前面对/触碰的刺激身份键（0=无特定刺激）。接进 `associative.orient` 让行为层读身份。
    pub stimulus_id: u32,
}

impl Observation {
    /// 从 JSON 解析（缺字段用默认，health/food 缺失则 None）。
    pub fn from_json(v: &Value) -> Option<Observation> {
        Some(Observation {
            health: v.get("health")?.as_f64()?,
            food: v.get("food")?.as_f64()?,
            thirst: v.get("thirst").and_then(|x| x.as_f64()).unwrap_or(0.0),
            cold: v.get("cold").and_then(|x| x.as_f64()).unwrap_or(0.0),
            is_night: v.get("is_night").and_then(|x| x.as_bool()).unwrap_or(false),
            threat_distance: v.get("threat_distance").and_then(|x| x.as_f64()),
            has_food: v.get("has_food").and_then(|x| x.as_bool()).unwrap_or(false),
            has_drops: v.get("has_drops").and_then(|x| x.as_bool()).unwrap_or(false),
            has_log: v.get("has_log").and_then(|x| x.as_bool()).unwrap_or(false),
            has_crop: v.get("has_crop").and_then(|x| x.as_bool()).unwrap_or(false),
            has_sheep: v.get("has_sheep").and_then(|x| x.as_bool()).unwrap_or(false),
            has_cow: v.get("has_cow").and_then(|x| x.as_bool()).unwrap_or(false),
            food_names: v
                .get("food_names")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            risk_aversion: v
                .get("risk_aversion")
                .and_then(|x| x.as_f64())
                .unwrap_or(DEFAULT_RISK_AVERSION),
            stimulus_id: v
                .get("stimulus_id")
                .and_then(|x| x.as_u64())
                .unwrap_or(0) as u32,
        })
    }
}

/// 情感反射响应：数值情绪 + 目标 + 优先食物（驱动动作层）。
#[derive(Debug, Clone)]
pub struct Response {
    /// 目标：flee / eat / explore / rest。
    pub goal: String,
    /// 效价（情绪）：-1..1，负=难受、正=满足。
    pub valence: f64,
    /// 唤醒：0..1。
    pub arousal: f64,
    /// 好奇：0..1。
    pub curiosity: f64,
    /// 恐惧：0..1。
    pub fear: f64,
    /// 优先吃的食物名（游戏常识：饱食点最高）；None = 无。
    pub preferred_food: Option<String>,
    /// 具体 Minecraft 动作（FEP 目标 → 效用分解的产物，脑的最终输出，Node 只执行）。
    pub action: McAction,
}

impl Response {
    fn new(
        goal: &str,
        valence: f64,
        arousal: f64,
        curiosity: f64,
        fear: f64,
        preferred_food: Option<String>,
    ) -> Self {
        Response {
            goal: goal.to_string(),
            valence,
            arousal,
            curiosity,
            fear,
            preferred_food,
            action: McAction::Rest, // 占位；decide/decide_oriented 会按最终 goal 覆盖。
        }
    }

    /// 序列化为 JSON（供 IPC 返回）。
    pub fn to_json(&self) -> Value {
        json!({
            "goal": self.goal,
            "valence": self.valence,
            "arousal": self.arousal,
            "curiosity": self.curiosity,
            "fear": self.fear,
            "preferred_food": self.preferred_food,
            "action": self.action.as_str(),
        })
    }
}

/// Minecraft 具体动作（脑→身体通路的最终词汇表）。
///
/// 这是 FEP 目标（flee/eat/explore/rest）的**下游分解**：`decide_oriented` 先定 goal（情绪+身份+滞后），
/// 再由 `utility_decide` 在 goal 内用效用 + 环境门控选出这个具体动作。Node（her.js）只执行、不决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum McAction {
    /// 战斗（威胁 + 血多）。
    Fight,
    /// 逃命（威胁 + 血少）。
    Flee,
    /// 吃（饿支配）。
    Eat,
    /// 喝水（渴支配）。
    Drink,
    /// 捡掉落物。
    Collect,
    /// 砍树（有原木 + 白天）。
    Chop,
    /// 收作物（有成熟作物 + 白天）。
    Farm,
    /// 剪羊毛（有羊 + 白天）。
    Shear,
    /// 挤奶（有牛 + 白天）。
    Milk,
    /// 休息/守夜。
    Rest,
    /// 探索。
    Explore,
}

impl McAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            McAction::Fight => "fight",
            McAction::Flee => "flee",
            McAction::Eat => "eat",
            McAction::Drink => "drink",
            McAction::Collect => "collect",
            McAction::Chop => "chop",
            McAction::Farm => "farm",
            McAction::Shear => "shear",
            McAction::Milk => "milk",
            McAction::Rest => "rest",
            McAction::Explore => "explore",
        }
    }
}

/// 威胁距离阈值（格）：低于此触发「逃命」本能。
pub const THREAT_DISTANCE: f64 = 14.0;

/// FEP 目标的**下游**：给定最终 goal，在 goal 内用效用 + 环境门控选具体 `McAction`。
///
/// 这是「效用 argmax」的正确落点（codex 裁决）：不是平级于 FEP 的第二决策源，而是 FEP 定
/// 目标之后、把目标分解成身体可执行的具体动作。环境门控（has_drops/has_log/…）让每个动作
/// 只在前提满足时可达，避免「collect=0.5 无门控压死其余」的退化。
pub fn utility_decide(goal: &str, obs: &Observation) -> McAction {
    match goal {
        // 威胁 → 战斗/逃命，按血量分（把 her.js 里 health>10 的阈值收进 Rust，避免死变体）。
        "flee" => {
            if obs.health > 10.0 {
                McAction::Fight
            } else {
                McAction::Flee
            }
        }
        // 亏空 → 渴/饿谁更急谁先（Rust 直接出 eat/drink，不再有 Node 侧 autoSurvive 残留分支）。
        "eat" => {
            let hungry = if obs.food < 6.0 { (6.0 - obs.food) / 6.0 } else { 0.0 };
            let thirsty = if obs.thirst > 0.5 { (obs.thirst - 0.5) / 0.5 } else { 0.0 };
            if thirsty > hungry {
                McAction::Drink
            } else {
                McAction::Eat
            }
        }
        "explore" => McAction::Explore,
        // 稳态/舒适：工作动作 argmax，每个都有环境门控；无工作则夜守夜、昼探索。
        "rest" => {
            let night = obs.is_night;
            let options = [
                (McAction::Collect, if obs.has_drops { 0.5 } else { 0.0 }),
                (McAction::Chop, if obs.has_log && !night { 0.4 } else { 0.0 }),
                (McAction::Farm, if obs.has_crop && !night { 0.3 } else { 0.0 }),
                (McAction::Shear, if obs.has_sheep && !night { 0.25 } else { 0.0 }),
                (McAction::Milk, if obs.has_cow && !night { 0.25 } else { 0.0 }),
                (McAction::Rest, if night { 0.35 } else { 0.05 }),
                (McAction::Explore, if night { 0.02 } else { 0.1 }),
            ];
            options
                .iter()
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(a, _)| *a)
                .unwrap_or(McAction::Rest)
        }
        _ => McAction::Rest,
    }
}

/// 无状态情感反射：`Observation → Response`。性格（risk_aversion）从 Observation 读。
/// 这是「情绪/性格/审美挂钩」的最小映射（用 mind 阈值常量），不是完整 FEP 心智。
pub fn decide(obs: &Observation) -> Response {
    let risk_aversion = obs.risk_aversion;
    let curiosity = 1.0 / (1.0 + risk_aversion);
    let threat = obs
        .threat_distance
        .map(|d| d < THREAT_DISTANCE)
        .unwrap_or(false);

    // 1. 效价（情绪）：食物 + 渴 + 冷 → 归一化。
    // 渴/冷权重必须压过「满食」的 +1.0：食物满(+1.0)时，渴满(1.3)或冷满(1.1)单独就能把净效价打成负，
    // 否则「满食但渴冷拉满」仍会错误地休息（实测暴露：thirst=1 + food=20 净得 +0.2 → rest）。
    let valence = ((obs.food - 10.0) / 10.0 - obs.thirst * 1.3 - obs.cold * 1.1).clamp(-1.0, 1.0);

    // 2. 唤醒 + 恐惧：威胁/夜/低血。
    let arousal = ((obs.is_night as u8 as f64) * 0.3
        + (1.0 - obs.health / 20.0) * 0.5
        + (threat as u8 as f64) * 0.3)
        .clamp(0.0, 1.0);
    let fear = ((threat as u8 as f64) * 0.8
        + (obs.is_night as u8 as f64) * 0.3
        + (1.0 - obs.health / 20.0) * 0.3)
        .clamp(0.0, 1.0);

    // 3. 本能（硬反射，最高优先）：威胁 → 逃命。
    if threat {
        return Response::new("flee", -0.8, 1.0, curiosity, 1.0, None);
    }

    // 4. 目标派生：效价 + 性格（塑形探索阈值）+ 是否有食物。
    let v = crate::soma::denormalize_valence(valence);
    let explore_threshold = HOMEOSTASIS_HYSTERESIS_HIGH + risk_aversion * 20.0;
    let goal_str = if v < RECOVER_VALENCE_FLOOR {
        // 深度亏空：有食物吃，没食物探索找（生存优先，好奇让位）。
        if obs.has_food {
            "eat"
        } else {
            "explore"
        }
    } else if v > explore_threshold {
        "explore"
    } else if v < 0.0 {
        if obs.has_food {
            "eat"
        } else {
            "explore"
        }
    } else {
        "rest"
    };

    // 游戏常识：饿时优先吃饱食点最高的。
    let preferred_food = best_food(obs.food_names.iter().map(|s| s.as_str()));
    let mut r = Response::new(goal_str, valence, arousal, curiosity, fear, preferred_food.map(String::from));
    // FEP 目标 → 具体动作（下游分解）。
    r.action = utility_decide(&r.goal, obs);
    r
}

/// 带身份联想的决策：无状态情感反射 + 身份键控联想（识别块 → 动作倾向）。
///
/// 这是「识别块→预测→动作」接进 Minecraft 身体的最小桥（codex 一审④「行为层不读身份」）。
/// - 学到的危险刺激（orient=Avoid）→ 即使无可见威胁也逃（身份特定危险，基础反射不逃）。
/// - 学到的好刺激（Approach）→ 保留趋近（不覆盖基础反射的吃/休息）。
/// - 无预测（Neutral）→ 回到基础反射。
pub fn decide_oriented(obs: &Observation, assoc: &Associative) -> Response {
    let mut r = decide(obs);
    match assoc.orient(obs.stimulus_id) {
        Orientation::Avoid => {
            if r.goal != "flee" {
                r.goal = "flee".to_string();
            }
            r.fear = r.fear.max(0.8);
            r.arousal = r.arousal.max(0.8);
        }
        Orientation::Approach => {
            // 学到的好刺激：基础反射已按效价处理吃/探索，这里不额外覆盖。
        }
        Orientation::Neutral => {}
    }
    // 身份联想可能把 goal 覆盖成 flee，故最终 goal 定稿后重算具体动作。
    r.action = utility_decide(&r.goal, obs);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs() -> Observation {
        Observation {
            health: 20.0,
            food: 15.0,
            thirst: 0.0,
            cold: 0.0,
            is_night: false,
            threat_distance: None,
            has_food: true,
            has_drops: false,
            has_log: false,
            has_crop: false,
            has_sheep: false,
            has_cow: false,
            food_names: vec![],
            risk_aversion: 1.0,
            stimulus_id: 0,
        }
    }

    /// 游戏常识接线：饿时从背包里选饱食点最高的吃。
    #[test]
    fn picks_best_food_when_hungry() {
        let mut o = obs();
        o.food = 3.0;
        o.food_names = vec!["apple".to_string(), "cooked_beef".to_string()];
        let r = decide(&o);
        assert_eq!(r.goal, "eat");
        assert_eq!(r.preferred_food.as_deref(), Some("cooked_beef"));
    }

    /// 本能：威胁 → 逃命（最高优先，先于其余）。
    #[test]
    fn threat_triggers_flee() {
        let mut o = obs();
        o.threat_distance = Some(5.0);
        let r = decide(&o);
        assert_eq!(r.goal, "flee");
        assert!(r.arousal > 0.9, "威胁应高唤醒");
        assert!(r.fear > 0.9, "威胁应高恐惧");
    }

    /// 效价驱动：饿（饱食低）→ 吃。
    #[test]
    fn hunger_drives_eat() {
        let mut o = obs();
        o.food = 3.0;
        let r = decide(&o);
        assert_eq!(r.goal, "eat");
        assert!(r.valence < -0.5, "饿应负效价");
    }

    /// 饿但背包无食物 → 探索找（has_food 生效，非死字段）。
    #[test]
    fn hunger_without_food_explores() {
        let mut o = obs();
        o.food = 3.0;
        o.has_food = false;
        let r = decide(&o);
        assert_eq!(r.goal, "explore");
    }

    /// 好奇驱动：盈余 + 冒险性格（低风险厌恶）→ 探索。
    #[test]
    fn surplus_and_adventurous_explores() {
        let mut o = obs();
        o.food = 15.0;
        o.risk_aversion = 0.0;
        let r = decide(&o);
        assert_eq!(r.goal, "explore");
        assert!(r.curiosity > 0.8, "冒险者应高好奇");
    }

    /// 谨慎性格（高风险厌恶）→ 盈余也休息（不探索）。
    #[test]
    fn cautious_personality_rests() {
        let mut o = obs();
        o.risk_aversion = 3.0;
        let r = decide(&o);
        assert_eq!(r.goal, "rest");
        assert!(r.curiosity < 0.3, "谨慎者应低好奇");
    }

    /// 响应可序列化。
    #[test]
    fn response_serializes() {
        let r = decide(&obs());
        let s = r.to_json().to_string();
        assert!(s.contains("\"goal\""));
        assert!(s.contains("\"fear\""));
    }

    /// Observation 从 JSON 解析。
    #[test]
    fn observation_parses_from_json() {
        let v = serde_json::json!({
            "health": 18.0,
            "food": 12.0,
            "thirst": 0.5,
            "cold": 0.2,
            "is_night": true,
            "threat_distance": 6.0,
            "has_food": false,
            "risk_aversion": 2.0,
            "stimulus_id": 3
        });
        let o = Observation::from_json(&v).unwrap();
        assert_eq!(o.health, 18.0);
        assert_eq!(o.thirst, 0.5);
        assert_eq!(o.risk_aversion, 2.0);
        assert!(!o.has_food);
        assert_eq!(o.stimulus_id, 3);
    }

    /// 身份特定危险（codex 一审④「行为层不读身份」的 Minecraft 杀线）：
    /// 无可见威胁，但学到的危险刺激仍触发逃；无身份学习时无威胁不逃。
    #[test]
    fn learned_danger_forces_flee_without_visible_threat() {
        let mut assoc = Associative::new(0.5);
        for _ in 0..50 {
            assoc.learn(3, -0.8); // 刺激 3 = 危险
        }
        let mut o = obs();
        o.stimulus_id = 3;
        o.threat_distance = None; // 无可见威胁
        let r = decide_oriented(&o, &assoc);
        assert_eq!(r.goal, "flee", "学到的危险应触发逃，即使无可见威胁");
        assert!(r.fear >= 0.8);

        // 对照：无身份学习 → 无威胁不逃（基础反射）。
        let r2 = decide_oriented(&o, &Associative::new(0.5));
        assert_ne!(r2.goal, "flee", "无身份学习时无威胁不应逃");
    }

    // ---- 效用决策（FEP 目标 → 具体动作）杀线：argmax 排序 + 环境门控 + 无死变体 ----

    /// 威胁 + 血多 → 战斗；血少 → 逃命（health>10 阈值在 Rust，无死变体）。
    #[test]
    fn flee_goal_splits_fight_vs_flee_by_health() {
        let mut o = obs();
        o.health = 16.0;
        assert_eq!(utility_decide("flee", &o), McAction::Fight);
        o.health = 5.0;
        assert_eq!(utility_decide("flee", &o), McAction::Flee);
    }

    /// 亏空 → 渴/饿谁更急谁先（Rust 直接出 drink/eat，无 Node 残留分支）。
    #[test]
    fn eat_goal_splits_drink_vs_eat_by_need() {
        let mut o = obs();
        o.food = 3.0; // 饿
        o.thirst = 0.0; // 不渴
        assert_eq!(utility_decide("eat", &o), McAction::Eat);
        o.thirst = 0.9; // 更渴
        assert_eq!(utility_decide("eat", &o), McAction::Drink);
    }

    /// explore 目标 → 探索。
    #[test]
    fn explore_goal_maps_to_explore() {
        assert_eq!(utility_decide("explore", &obs()), McAction::Explore);
    }

    /// rest 目标内 argmax：环境门控，每个动作只在前提满足时可达（codex 修点）。
    #[test]
    fn rest_goal_gates_work_actions_by_env() {
        // 无任何环境机会 + 白天 → 探索（0.1 > 休息 0.05）。
        assert_eq!(utility_decide("rest", &obs()), McAction::Explore);
        // 有掉落物 → 捡（0.5 最高）。
        let mut o = obs();
        o.has_drops = true;
        assert_eq!(utility_decide("rest", &o), McAction::Collect);
        // 有原木（白天）→ 砍（0.4）。
        let mut o = obs();
        o.has_log = true;
        assert_eq!(utility_decide("rest", &o), McAction::Chop);
        // 有成熟作物 → 收（0.3）。
        let mut o = obs();
        o.has_crop = true;
        assert_eq!(utility_decide("rest", &o), McAction::Farm);
        // 有羊 → 剪（0.25）。
        let mut o = obs();
        o.has_sheep = true;
        assert_eq!(utility_decide("rest", &o), McAction::Shear);
        // 有牛 → 挤奶（0.25）。
        let mut o = obs();
        o.has_cow = true;
        assert_eq!(utility_decide("rest", &o), McAction::Milk);
    }

    /// 夜 → 守夜/休息压过探索；夜也不砍树/不收作物（日程调度）。
    #[test]
    fn night_gates_to_rest_and_blocks_work() {
        let mut o = obs();
        o.is_night = true;
        o.has_log = true; // 夜里即使有原木也不砍
        assert_eq!(utility_decide("rest", &o), McAction::Rest);
    }

    /// decide 全链路：Response.action 由最终 goal 分解，且身份覆盖 flee 后动作同步更新。
    #[test]
    fn decide_response_carries_action() {
        let mut o = obs();
        o.risk_aversion = 3.0; // 谨慎 → rest goal
        let r = decide(&o);
        assert_eq!(r.goal, "rest");
        assert_eq!(r.action, utility_decide(&r.goal, &o));

        // 身份覆盖 flee 后，动作应变成 Fight/Flee（而非残留 rest 动作）。
        let mut assoc = Associative::new(0.5);
        for _ in 0..50 {
            assoc.learn(3, -0.8);
        }
        let mut o2 = obs();
        o2.stimulus_id = 3;
        o2.threat_distance = None;
        o2.health = 16.0;
        let r2 = decide_oriented(&o2, &assoc);
        assert_eq!(r2.goal, "flee");
        assert_eq!(r2.action, McAction::Fight);
    }

    /// JSON 序列化带 action 字段。
    #[test]
    fn response_json_has_action_field() {
        let r = decide(&obs());
        let s = r.to_json().to_string();
        assert!(s.contains("\"action\""), "JSON 应带 action 字段");
    }
}
