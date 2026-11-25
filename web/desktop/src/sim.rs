//! 真·后端：2D 生态生命体（物件 + 属性 + 感官 + 动作 + 情绪）
//!
//! 世界 = 2D 场地 [0,1]×[0,1]，散落着**有真实属性的物件**（温度/硬度/湿度/能量）：
//!   食物(暖软可吃) 水(冷湿可喝) 石头(冷硬可推) 树(粗糙可遮) 光(暖)
//! 她有 2D 位置 + 三种需求（饿/渴/冷），四种感官 + 动作：
//!   看见(视觉半径) / 触碰(触觉半径) / 感受(温度→情绪) / 做(吃/喝/靠)
//! 情绪从「她碰到了什么」实时算出来：摸冷→冷/不适，摸暖→暖/安心，饿→恐惧，游荡→好奇。

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use life::associative::Orientation;
use life::evolve::{fitness, generation_efficient, Genome};
use life::minecraft_mind::{decide, Observation};
use life::pipeline::SharedBrain;
use life::soma::Action;

/// 简单本地 RNG（xorshift32 + Box-Muller 高斯），替代旧 crate `cyber-life-rust` 的 Rng。
/// 生命体 2D 身体的随机移动/探索只需要均匀 + 高斯，不依赖任何外部 crate。
#[derive(Clone, Copy)]
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed.wrapping_add(0x9E37_79B9) }
    }
    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u32() >> 8) as f64 / (1u32 << 24) as f64
    }
    pub fn gaussian(&mut self) -> f64 {
        // Box-Muller：两个均匀 → 标准正态。
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

pub const SEE_RADIUS: f64 = 0.4;    // 视觉半径
pub const TOUCH_RADIUS: f64 = 0.05; // 触觉半径
pub const HUNGER_RATE: f64 = 0.010;
pub const THIRST_RATE: f64 = 0.013;
pub const COLD_RATE: f64 = 0.008;
pub const MOVE_COST: f64 = 0.004;
pub const BASE_SPEED: f64 = 0.020;
/// 连续进化间隔：每这么多 tick 跑一代（10Hz 下 500 tick = 50 秒一代）。
pub const EVOLUTION_INTERVAL: u64 = 500;

/// 物件类型。
#[derive(Clone, Copy, PartialEq)]
pub enum ObjKind {
    Food,
    Water,
    Rock,
    Tree,
    Light,
    /// 荆棘：危险刺激——碰到就割伤（负后果），associative 学成 Avoid，身体逃开。
    Thorn,
}

impl ObjKind {
    pub fn name(&self) -> &'static str {
        match self {
            ObjKind::Food => "食物",
            ObjKind::Water => "水",
            ObjKind::Rock => "石头",
            ObjKind::Tree => "树",
            ObjKind::Light => "光",
            ObjKind::Thorn => "荆棘",
        }
    }
    pub fn key(&self) -> &'static str {
        match self {
            ObjKind::Food => "food",
            ObjKind::Water => "water",
            ObjKind::Rock => "rock",
            ObjKind::Tree => "tree",
            ObjKind::Light => "light",
            ObjKind::Thorn => "thorn",
        }
    }
    pub fn from_key(k: &str) -> Option<ObjKind> {
        match k {
            "food" => Some(ObjKind::Food),
            "water" => Some(ObjKind::Water),
            "rock" => Some(ObjKind::Rock),
            "tree" => Some(ObjKind::Tree),
            "light" => Some(ObjKind::Light),
            "thorn" => Some(ObjKind::Thorn),
            _ => None,
        }
    }
    /// 刺激身份键（统一命名空间 `life::identity`，codex 缺口2）：2D 和 Minecraft 用同一套语义。
    pub fn stimulus_id(&self) -> u32 {
        match self {
            ObjKind::Food => life::identity::FOOD,
            ObjKind::Water => life::identity::WATER,
            ObjKind::Rock => life::identity::ROCK,
            ObjKind::Tree => life::identity::TREE,
            ObjKind::Light => life::identity::LIGHT,
            ObjKind::Thorn => life::identity::THORN,
        }
    }
}

/// 物件：现实属性的载体。
#[derive(Clone, Copy)]
pub struct Obj {
    pub kind: ObjKind,
    pub x: f64,
    pub y: f64,
    pub temp: f64,     // -1 冷 .. 1 暖
    pub hardness: f64, // 0 软 .. 1 硬
    pub wetness: f64,  // 0 干 .. 1 湿
    pub energy: f64,   // 吃/喝的能量值
}

impl Obj {
    fn make(kind: ObjKind, x: f64, y: f64) -> Obj {
        match kind {
            ObjKind::Food => Obj { kind, x, y, temp: 0.5, hardness: 0.2, wetness: 0.3, energy: 1.8 },
            ObjKind::Water => Obj { kind, x, y, temp: -0.5, hardness: 0.0, wetness: 1.0, energy: 0.9 },
            ObjKind::Rock => Obj { kind, x, y, temp: -0.4, hardness: 0.9, wetness: 0.1, energy: 0.0 },
            ObjKind::Tree => Obj { kind, x, y, temp: 0.1, hardness: 0.6, wetness: 0.4, energy: 0.4 },
            ObjKind::Light => Obj { kind, x, y, temp: 0.8, hardness: 0.0, wetness: 0.0, energy: 0.2 },
            ObjKind::Thorn => Obj { kind, x, y, temp: -0.6, hardness: 1.0, wetness: 0.0, energy: 0.0 },
        }
    }
}

#[derive(Clone, Copy)]
pub struct Edges {
    pub energy_to_resolution: bool,
    pub energy_to_depth: bool,
    pub energy_to_exploration: bool,
    pub error_to_arousal: bool,
    pub arousal_to_temperature: bool,
    pub memory_to_prediction: bool,
    pub valence_to_decision: bool,
}

impl Default for Edges {
    fn default() -> Self {
        Edges {
            energy_to_resolution: true,
            energy_to_depth: true,
            energy_to_exploration: true,
            error_to_arousal: true,
            arousal_to_temperature: true,
            memory_to_prediction: true,
            valence_to_decision: true,
        }
    }
}

pub struct Sim {
    pub edges: Edges,
    pub objects: Vec<Obj>,   // 物件
    pub x: f64,              // 2D 位置
    pub y: f64,
    pub hunger: f64,
    pub thirst: f64,
    pub cold: f64,
    pub energy: f64,
    pub valence: f64,
    pub arousal: f64,
    pub fear: f64,
    pub curiosity: f64,
    pub surprise: f64,
    // 感官
    pub seen: String,         // 看见的最近物件类型
    pub touching: String,     // 正在触碰的物件类型（无=空）
    pub touching_id: u32,     // 正在触碰的物件身份键（0=无）
    /// 共享脑（life 的 SharedBrain）：2D 身体的「碰到X→后果」喂回这里，闭环。
    /// 方向 2：与 mind_server 同类型——若接线，2D 和 Minecraft 共用同一个 SharedBrain 实例。
    pub brain: SharedBrain,
    /// mind_server 连接失败标记：一旦失败就不再每步重试 TCP（避免慢连接拖慢 10Hz loop），
    /// 直接降级本地。
    brain_link_failed: bool,
    /// 识别块产出（life 的 associative.orient）：学到的「这个刺激是好是坏 → 趋近/回避/中性」。
    /// 完整版 C 的关键——不只是算出来，还拿去调制移动（Avoid→逃离）。
    pub orient: Orientation,
    /// 可遗传基因组（life 的 Genome）：连续进化循环的载体——每 N 步变异+选择一代。
    pub genome: Genome,
    /// 进化代数（从 0 起，每完成一代 +1）。
    pub generation: u64,
    /// 进化历史：[(代数, 该代最优存活 tick)]，供 UI 画「代代变强」曲线。
    pub evolution_history: Vec<(u64, u64)>,
    pub feels_warmth: f64,    // 感受到的暖 0..1
    pub feels_comfort: f64,   // 舒适度 0..1
    pub memory: Vec<(f64, f64)>, // 记住的物件位置
    pub rng: Rng,
    pub tick: u64,
    pub eaten: u64,
    pub drank: u64,
    pub d: f64,
    pub dist: f64,
    pub err_hist: Vec<f64>,
}

impl Sim {
    pub fn new(seed: u32) -> Self {
        let rng = Rng::new(seed ^ 0x5EED);
        let objects = vec![
            Obj::make(ObjKind::Food, 0.2, 0.3),
            Obj::make(ObjKind::Food, 0.8, 0.7),
            Obj::make(ObjKind::Food, 0.6, 0.2),
            Obj::make(ObjKind::Food, 0.3, 0.8),
            Obj::make(ObjKind::Water, 0.1, 0.5),
            Obj::make(ObjKind::Water, 0.9, 0.4),
            Obj::make(ObjKind::Rock, 0.5, 0.5),
            Obj::make(ObjKind::Rock, 0.7, 0.9),
            Obj::make(ObjKind::Tree, 0.15, 0.15),
            Obj::make(ObjKind::Light, 0.85, 0.85),
            Obj::make(ObjKind::Thorn, 0.45, 0.45), // 危险刺激：割伤
        ];
        let mut s = Sim {
            edges: Edges::default(),
            objects,
            x: 0.5,
            y: 0.5,
            hunger: 0.3,
            thirst: 0.3,
            cold: 0.2,
            energy: 8.0,
            valence: 0.0,
            arousal: 0.2,
            fear: 0.0,
            curiosity: 0.3,
            surprise: 0.0,
            seen: String::new(),
            touching: String::new(),
            touching_id: 0,
            brain: SharedBrain::new(),
            brain_link_failed: false,
            orient: Orientation::Neutral,
            genome: Genome::new(1.0, 10.0),
            generation: 0,
            evolution_history: Vec::new(),
            feels_warmth: 0.5,
            feels_comfort: 0.6,
            memory: Vec::new(),
            rng,
            tick: 0,
            eaten: 0,
            drank: 0,
            d: 0.3,
            dist: 0.2,
            err_hist: Vec::new(),
        };
        for _ in 0..10 {
            s.step();
        }
        s
    }

    /// 启动时优先读存档（她的位置/需求/情绪/物件），读不到才从零开始。
    pub fn load_or_new(seed: u32) -> Self {
        Self::from_save().unwrap_or_else(|| Self::new(seed))
    }

    fn save_path() -> PathBuf {
        // 依次试 LOCALAPPDATA / APPDATA / exe 同目录，保证一定能落盘
        for key in ["LOCALAPPDATA", "APPDATA"] {
            if let Ok(base) = std::env::var(key) {
                if !base.is_empty() {
                    let dir = PathBuf::from(&base).join("observatory");
                    if std::fs::create_dir_all(&dir).is_ok() {
                        return dir.join("her-state.json");
                    }
                }
            }
        }
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("observatory.exe"));
        let dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let _ = std::fs::create_dir_all(&dir);
        dir.join("her-state.json")
    }

    fn from_save() -> Option<Self> {
        let s = std::fs::read_to_string(Self::save_path()).ok()?;
        let v: Value = serde_json::from_str(&s).ok()?;
        Self::from_state(&v)
    }

    pub fn save(&self) {
        let p = Self::save_path();
        if let Ok(js) = serde_json::to_string_pretty(&self.to_state()) {
            if let Err(e) = std::fs::write(&p, js) {
                eprintln!("[observatory] 存档失败 {}: {e}", p.display());
            }
        }
    }

    /// 完整状态快照（供 /api/state 之外的重启续命用）。
    pub fn to_state(&self) -> Value {
        let objects: Vec<Value> = self.objects.iter().map(|o| {
            json!({"k": o.kind.key(), "x": o.x, "y": o.y})
        }).collect();
        let memory: Vec<Value> = self.memory.iter().map(|(x, y)| json!([x, y])).collect();
        json!({
            "v": 1,
            "x": self.x, "y": self.y,
            "hunger": self.hunger, "thirst": self.thirst, "cold": self.cold,
            "energy": self.energy,
            "valence": self.valence, "arousal": self.arousal,
            "fear": self.fear, "curiosity": self.curiosity, "surprise": self.surprise,
            "seen": self.seen, "touching": self.touching, "touching_id": self.touching_id,
            "feels_warmth": self.feels_warmth, "feels_comfort": self.feels_comfort,
            "tick": self.tick, "eaten": self.eaten, "drank": self.drank,
            "generation": self.generation,
            "genome": {
                "metabolism_decay_raw": self.genome.metabolism_decay_raw,
                "instinct_threshold_raw": self.genome.instinct_threshold_raw,
                "generative_order_raw": self.genome.generative_order_raw,
            },
            "evolution": self.evolution_history.iter().map(|(g, f)| json!([g, f])).collect::<Vec<_>>(),
            "d": self.d, "dist": self.dist,
            "err_hist": self.err_hist,
            "memory": memory,
            "objects": objects,
            "edges": {
                "E1": self.edges.energy_to_resolution,
                "E2": self.edges.energy_to_depth,
                "E3": self.edges.energy_to_exploration,
                "E4": self.edges.error_to_arousal,
                "E5": self.edges.arousal_to_temperature,
                "E6": self.edges.memory_to_prediction,
                "E7": self.edges.valence_to_decision
            }
        })
    }

    /// 从状态快照重建（rng 重新播种——跨重启探索随机性不必延续，生存状态才延续）。
    pub fn from_state(v: &Value) -> Option<Self> {
        let f = |k: &str, d: f64| v.get(k).and_then(|x| x.as_f64()).unwrap_or(d);

        let mut objects: Vec<Obj> = Vec::new();
        if let Some(arr) = v.get("objects").and_then(|x| x.as_array()) {
            for o in arr {
                let kind = o.get("k").and_then(|x| x.as_str()).and_then(ObjKind::from_key)?;
                let x = o.get("x").and_then(|x| x.as_f64()).unwrap_or(0.5);
                let y = o.get("y").and_then(|x| x.as_f64()).unwrap_or(0.5);
                objects.push(Obj::make(kind, x, y));
            }
        }
        if objects.is_empty() {
            return None;
        }

        let mut memory: Vec<(f64, f64)> = Vec::new();
        if let Some(arr) = v.get("memory").and_then(|x| x.as_array()) {
            for m in arr {
                if let (Some(x), Some(y)) = (
                    m.get(0).and_then(|x| x.as_f64()),
                    m.get(1).and_then(|x| x.as_f64()),
                ) {
                    memory.push((x, y));
                }
            }
        }
        let err_hist: Vec<f64> = v.get("err_hist").and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
            .unwrap_or_default();

        let eobj = v.get("edges").cloned().unwrap_or(json!({}));
        let eb = |k: &str, d: bool| eobj.get(k).and_then(|x| x.as_bool()).unwrap_or(d);
        let edges = Edges {
            energy_to_resolution: eb("E1", true),
            energy_to_depth: eb("E2", true),
            energy_to_exploration: eb("E3", true),
            error_to_arousal: eb("E4", true),
            arousal_to_temperature: eb("E5", true),
            memory_to_prediction: eb("E6", true),
            valence_to_decision: eb("E7", true),
        };

        Some(Sim {
            edges,
            objects,
            x: f("x", 0.5).clamp(0.0, 1.0),
            y: f("y", 0.5).clamp(0.0, 1.0),
            hunger: f("hunger", 0.3).clamp(0.0, 1.0),
            thirst: f("thirst", 0.3).clamp(0.0, 1.0),
            cold: f("cold", 0.2).clamp(0.0, 1.0),
            energy: f("energy", 8.0),
            valence: f("valence", 0.0),
            arousal: f("arousal", 0.2),
            fear: f("fear", 0.0),
            curiosity: f("curiosity", 0.3),
            surprise: f("surprise", 0.0),
            seen: v.get("seen").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            touching: v.get("touching").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            touching_id: v.get("touching_id").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
            brain: SharedBrain::new(), // 重启重置（全新共享脑，隔离杀线）
            brain_link_failed: false,
            orient: Orientation::Neutral,
            genome: Genome::new_with_order(
                v.get("genome").and_then(|g| g.get("metabolism_decay_raw")).and_then(|x| x.as_f64()).unwrap_or(1.0),
                v.get("genome").and_then(|g| g.get("instinct_threshold_raw")).and_then(|x| x.as_f64()).unwrap_or(10.0),
                v.get("genome").and_then(|g| g.get("generative_order_raw")).and_then(|x| x.as_u64()).unwrap_or(1) as u8,
            ),
            generation: v.get("generation").and_then(|x| x.as_u64()).unwrap_or(0),
            evolution_history: v.get("evolution").and_then(|e| e.as_array()).map(|a| {
                a.iter().filter_map(|p| {
                    let g = p.get(0).and_then(|x| x.as_u64())?;
                    let f = p.get(1).and_then(|x| x.as_u64())?;
                    Some((g, f))
                }).collect()
            }).unwrap_or_default(),
            feels_warmth: f("feels_warmth", 0.5),
            feels_comfort: f("feels_comfort", 0.6),
            memory,
            rng: Rng::new(0x5EED),
            tick: v.get("tick").and_then(|x| x.as_u64()).unwrap_or(0),
            eaten: v.get("eaten").and_then(|x| x.as_u64()).unwrap_or(0),
            drank: v.get("drank").and_then(|x| x.as_u64()).unwrap_or(0),
            d: f("d", 0.3),
            dist: f("dist", 0.2),
            err_hist,
        })
    }

    fn dist_to(&self, o: &Obj) -> f64 {
        ((o.x - self.x).powi(2) + (o.y - self.y).powi(2)).sqrt()
    }

    fn nearest_of(&self, kind: ObjKind) -> Option<(usize, f64)> {
        let mut best = None;
        for (i, o) in self.objects.iter().enumerate() {
            if o.kind == kind {
                let d = self.dist_to(o);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some((i, d));
                }
            }
        }
        best
    }

    fn nearest_visible(&self) -> Option<(usize, f64, ObjKind)> {
        let see = if self.edges.energy_to_resolution && self.energy <= 0.0 { SEE_RADIUS * 0.5 } else { SEE_RADIUS };
        let mut best = None;
        for (i, o) in self.objects.iter().enumerate() {
            let d = self.dist_to(o);
            if d < see {
                if best.map(|(_, bd, _)| d < bd).unwrap_or(true) {
                    best = Some((i, d, o.kind));
                }
            }
        }
        best
    }

    /// 方案 C：情绪源下沉——valence 来自 life 的 mind（无状态情感反射），不是本地硬编码。
    /// 把 2D 身体的饥饿/渴/冷/触碰物件映射成 life 的 `Observation`，取 life 算出的效价。
    /// 闭环：`self.valence` 回写后，`step` 里的 `valence_bias` 会调制移动速度（情绪真影响行为）。
    fn life_valence(&self) -> f64 {
        let obs = Observation {
            health: 20.0,
            food: (1.0 - self.hunger) * 20.0, // 饥饿(0..1) → 饱食(0..20)
            thirst: self.thirst,
            cold: self.cold,
            is_night: false,
            threat_distance: None, // 2D 生态无威胁实体
            has_food: self
                .objects
                .iter()
                .any(|o| o.kind == ObjKind::Food && self.dist_to(o) < TOUCH_RADIUS),
            food_names: Vec::new(),
            risk_aversion: 1.0,
            stimulus_id: self.touching_id,
        };
        decide(&obs).valence
    }

    /// 方向 2「最高上限」+ C 完整版 + codex 缺口3（consolidation 接运行时）：
    /// 把 outcome 喂给**共享脑**（`brain.feed` = 联想学习 + 记忆巩固 recall→SNN→alaya→level，
    /// 不只是 associative.learn），并**总是喂本地缓存**；mind_server 可达时再同步共享实例。
    fn feed_brain(&mut self, stimulus_id: u32, outcome: f64, valence: f64, action: Action) {
        use std::io::Write;
        // 1. 总是喂本地（缓存，供 read_orient 读）：feed 含巩固，运行时真的触发回忆→升级。
        self.brain.feed(stimulus_id, outcome, valence, action);
        // 2. 尝试同步共享脑（mind_server）；失败过一次就不再重试（避免慢连接拖慢 10Hz loop）。
        if !self.brain_link_failed {
            let payload = format!("{{\"stimulus_id\":{stimulus_id},\"outcome\":{outcome}}}\n");
            let ok = std::net::TcpStream::connect("127.0.0.1:17322")
                .and_then(|mut s| s.write_all(payload.as_bytes()))
                .is_ok();
            if !ok {
                self.brain_link_failed = true;
            }
        }
    }

    /// 读共享脑（本地缓存）的 orient：识别块产出（这个刺激学成了好/坏 → 趋近/回避/中性）。
    /// 用**泛化**（数值距离相似度加权），不是精确 stimulus_id——「摸到一块新荆棘」也能借鉴
    /// 「摸过荆棘」的已有预测（codex 审计第 5 条：泛化预测进决策，不是只算不用）。
    fn read_orient(&self, stimulus_id: u32) -> Orientation {
        let similarity = |x: u32, y: u32| 1.0 / (1.0 + (x as i64 - y as i64).abs() as f64);
        self.brain.orient_generalized(stimulus_id, similarity)
    }

    /// 连续进化（把「进化」从测试函数接进运行循环）：每 EVOLUTION_INTERVAL 步跑一代——
    /// 变异 8 个后代 → 帕累托选优 → 替换当前基因组，记录 (代数, 最优存活) 供 UI 画曲线。
    /// 这样「她的基因组代代变异变强」是**一直自动在跑**的，不是只在 cargo test 里。
    fn evolve_step(&mut self) {
        let seed = self.tick ^ 0xE0E0;
        if let Some(best) = generation_efficient(&self.genome, seed, 8, 200.0, 100) {
            let surv = fitness(&best, 200.0, 100);
            self.genome = best;
            self.generation += 1;
            self.evolution_history.push((self.generation, surv));
        }
    }

    /// 基因组 → 2D 身体行为参数（让进化的结果真正改变「她」的行为，不是只进化 life 的 soma）。
    /// 返回 (需求增长倍率, 觅食阈值, 探索概率)：
    /// - metabolism_decay_raw → 饿/渴/冷多快（越高饿得越快、越难活）；
    /// - instinct_threshold_raw → 何时觅食（越高越早去觅食）；
    /// - generative_order_raw → 探索倾向（阶越高越好奇、越爱到处走）。
    fn genome_params(&self) -> (f64, f64, f64) {
        let need_scale = self.genome.metabolism_decay_raw.clamp(0.5, 2.0);
        let seek = (self.genome.instinct_threshold_raw / 25.0).clamp(0.1, 0.8);
        let explore = (0.1 + self.genome.generative_order_raw as f64 * 0.04).clamp(0.1, 0.5);
        (need_scale, seek, explore)
    }

    pub fn step(&mut self) {
        let e = self.edges;
        // 进化的结果真正改变「她」的行为：基因组 → 需求增长倍率 / 觅食阈值 / 探索概率。
        let (need_scale, seek_threshold, explore_prob) = self.genome_params();
        let prev_hunger = self.hunger;
        let prev_thirst = self.thirst;
        let prev_cold = self.cold;

        // —— 看见（视觉）——
        let see = if e.energy_to_resolution && self.energy <= 0.0 { SEE_RADIUS * 0.5 } else { SEE_RADIUS };
        let visible: Vec<Obj> = self.objects.iter().filter(|o| self.dist_to(o) < see).copied().collect();
        let seen = visible.iter().min_by(|a, b| {
            let da = self.dist_to(a);
            let db = self.dist_to(b);
            da.partial_cmp(&db).unwrap()
        });
        self.seen = seen.map(|o| o.kind.name().to_string()).unwrap_or_default();

        // —— 触碰（触觉）——
        let touch = self.objects.iter().find(|o| self.dist_to(o) < TOUCH_RADIUS);
        let touching = touch.map(|o| o.kind);
        self.touching = touching.map(|k| k.name()).unwrap_or("").to_string();
        self.touching_id = touching.map(|k| k.stimulus_id()).unwrap_or(0);

        // —— 识别块（C 完整版）：读共享脑的 orient，学到的危险刺激 → 回避。——
        self.orient = self.read_orient(self.touching_id);
        let touching_pos = touch.map(|o| (o.x, o.y));

        // —— 感受（温度→情绪）——
        if let Some(o) = touch {
            self.feels_warmth = (self.feels_warmth + 0.3 * ((o.temp + 1.0) / 2.0 - self.feels_warmth)).clamp(0.0, 1.0);
            let comfort = match o.kind {
                ObjKind::Food | ObjKind::Light | ObjKind::Tree => 0.8,
                ObjKind::Water | ObjKind::Rock => 0.3,
                ObjKind::Thorn => 0.2, // 荆棘不舒服
            };
            self.feels_comfort = (self.feels_comfort + 0.3 * (comfort - self.feels_comfort)).clamp(0.0, 1.0);
        } else {
            // 没碰到东西：冷（没遮蔽/没光）→ 舒适下降，暖也略降。
            self.feels_warmth = (self.feels_warmth * 0.98).max(0.0);
            self.feels_comfort = (self.feels_comfort * 0.99).max(0.0);
        }

        // —— 需求增长 ——
        self.hunger = (self.hunger + HUNGER_RATE * need_scale).min(1.0);
        self.thirst = (self.thirst + THIRST_RATE * need_scale).min(1.0);
        let near_warm = self.objects.iter().any(|o| matches!(o.kind, ObjKind::Light | ObjKind::Tree) && self.dist_to(o) < 0.15);
        self.cold = if near_warm { (self.cold - COLD_RATE * 2.0).max(0.0) } else { (self.cold + COLD_RATE).min(1.0) };

        // —— 决策：选目标（需求驱动），但识别到的危险（Avoid）覆盖成逃离。——
        let target: Option<(f64, f64)> = if self.orient == Orientation::Avoid && self.touching_id != 0 {
            // 逃离危险刺激：往触碰物的反方向跑。
            touching_pos.map(|(tx, ty)| (self.x - (tx - self.x), self.y - (ty - self.y)))
        } else if self.hunger > seek_threshold {
            self.nearest_of(ObjKind::Food).map(|(i, _)| (self.objects[i].x, self.objects[i].y))
        } else if self.thirst > 0.5 {
            self.nearest_of(ObjKind::Water).map(|(i, _)| (self.objects[i].x, self.objects[i].y))
        } else if self.cold > 0.5 {
            self.nearest_of(ObjKind::Light).or(self.nearest_of(ObjKind::Tree)).map(|(i, _)| (self.objects[i].x, self.objects[i].y))
        } else {
            None
        };

        // —— 移动 ——
        let explore = if e.energy_to_exploration && self.energy <= 0.0 { 0.0 } else { explore_prob };
        let (dx, dy) = if let Some((tx, ty)) = target {
            if self.rng.next_f64() > explore {
                let ddx = tx - self.x;
                let ddy = ty - self.y;
                let n = (ddx * ddx + ddy * ddy).sqrt().max(1e-6);
                (ddx / n, ddy / n)
            } else {
                (self.rng.gaussian(), self.rng.gaussian())
            }
        } else {
            // 游荡探索
            (self.rng.gaussian(), self.rng.gaussian())
        };
        let temp = if e.arousal_to_temperature { 0.05 + 0.1 * self.arousal } else { 0.05 };
        let valence_bias = if e.valence_to_decision { 0.03 * self.valence } else { 0.0 };
        let sp = BASE_SPEED + valence_bias;
        // 抖动压到方向步长的零头：原 temp=0.05~0.15 比步长 0.02 大 3~7 倍，
        // 把方向信号淹成布朗运动 =「原地打转」。现在 temp*0.03 ≈ 0.0015~0.0045。
        let jitter = temp * 0.03;
        let nx = self.x + dx * sp + jitter * self.rng.gaussian();
        let ny = self.y + dy * sp + jitter * self.rng.gaussian();
        self.x = nx.clamp(0.0, 1.0);
        self.y = ny.clamp(0.0, 1.0);
        self.energy -= MOVE_COST;

        // —— 动作：吃 / 喝 / 靠 ——
        self.surprise = (self.surprise * 0.9).min(1.0);
        if let Some(o) = self.objects.iter().copied().find(|o| self.dist_to(o) < TOUCH_RADIUS) {
            match o.kind {
                ObjKind::Food => {
                    self.energy += o.energy;
                    self.hunger = 0.0;
                    self.valence = (self.valence + 0.6).min(1.0);
                    self.eaten += 1;
                    self.surprise = (self.surprise + 0.5).min(1.0);
                    // 食物重生到随机位置
                    if let Some(i) = self.objects.iter().position(|p| p.x == o.x && p.y == o.y) {
                        self.objects[i].x = self.rng.next_f64();
                        self.objects[i].y = self.rng.next_f64();
                    }
                }
                ObjKind::Water => {
                    self.energy += o.energy * 0.6;
                    self.thirst = 0.0;
                    self.drank += 1;
                    self.valence = (self.valence + 0.4).min(1.0);
                    if let Some(i) = self.objects.iter().position(|p| p.x == o.x && p.y == o.y) {
                        self.objects[i].x = self.rng.next_f64();
                        self.objects[i].y = self.rng.next_f64();
                    }
                }
                ObjKind::Tree | ObjKind::Light => {
                    // 靠树/近光：恢复一点、缓解冷。
                    self.energy = (self.energy + 0.05).min(20.0);
                    self.cold = (self.cold - 0.02).max(0.0);
                }
                ObjKind::Rock => {
                    // 推石头：石头被推动一点点（她"能做事"）。
                    if let Some(i) = self.objects.iter().position(|p| p.x == o.x && p.y == o.y) {
                        self.objects[i].x = (self.objects[i].x + (o.x - self.x) * 0.2).clamp(0.0, 1.0);
                        self.objects[i].y = (self.objects[i].y + (o.y - self.y) * 0.2).clamp(0.0, 1.0);
                    }
                }
                ObjKind::Thorn => {
                    // 荆棘割伤：负后果（冷增加=痛、能量损失）。associative 学成「荆棘→坏」→ orient Avoid → 身体逃开。
                    // 冷 +0.3 使需求差分 outcome ≈ -0.3，明确负于 orient 的 -0.1 阈值。
                    self.cold = (self.cold + 0.3).min(1.0);
                    self.energy = (self.energy - 0.3).max(0.0);
                    self.valence = (self.valence - 0.3).clamp(-1.0, 1.0);
                    self.surprise = (self.surprise + 0.3).min(1.0);
                }
            }
        }

        // —— 记忆（记住见过的物件位置）——
        let mem_cap = if e.energy_to_depth && self.energy <= 0.0 { 2 } else { 8 };
        if let Some((_, _, k)) = self.nearest_visible() {
            let o = self.objects.iter().find(|o| o.kind == k).map(|o| (o.x, o.y));
            if let Some(p) = o {
                self.memory.push(p);
            }
        }
        while self.memory.len() > mem_cap {
            self.memory.remove(0);
        }

        // —— 情绪实时计算（方案 C：情绪源下沉到 life，valence 来自 life 的 mind，非本地硬编码）——
        let life_v = self.life_valence();
        self.valence += 0.06 * (life_v - self.valence);
        // arousal 加衰减：原来只涨不跌、1 秒内钉死 1.0；现在随「最近在动」起伏
        let activity = ((dx.abs() + dy.abs()) / 2.0).min(1.0);
        self.arousal = (self.arousal * 0.90 + 0.10 * activity).min(1.0);
        self.fear = ((self.hunger.max(self.cold)) * (1.0 - self.feels_comfort)).min(1.0);
        self.curiosity = if target.is_none() { explore } else { explore * 0.4 };
        self.dist = self.nearest_visible().map(|(_, d, _)| d).unwrap_or(SEE_RADIUS);
        self.d = ((self.hunger * 0.5 + self.cold * 0.3 + (self.dist * 1.5).min(0.2)).clamp(0.0, 1.0)).min(1.0);

        self.err_hist.push(self.dist);
        if self.err_hist.len() > 60 {
            self.err_hist.remove(0);
        }

        // —— 联想学习闭环（方向 1）：把「碰到X → 后果（需求满足变化）」喂回 life 的 Associative ——
        // 食物→饥饿下降（正后果）、石头→无需求变化（≈0）。用需求满足差分而非 valence 差分，
        // 因为 valence 会在 1.0 饱和（吃几口就到顶、差分变 0），需求差分不饱和、能持续反映生存后果。
        let outcome = ((prev_hunger - self.hunger) + (prev_thirst - self.thirst) + (prev_cold - self.cold))
            .clamp(-1.0, 1.0);
        // 动作映射（供巩固的 alaya 桶）：吃/喝(1,2)→Eat，摸到东西(3..6)→Explore，没碰(0)→Rest。
        let action = match self.touching_id {
            1 | 2 => Action::Eat,
            0 => Action::Rest,
            _ => Action::Explore,
        };
        // 方向 2 最高上限 + 缺口3：喂共享脑（feed 含巩固），不可达降级本地。
        self.feed_brain(self.touching_id, outcome, self.valence, action);

        self.tick += 1;

        // 连续进化：每 EVOLUTION_INTERVAL 步跑一代（自动、一直在跑，不是只在测试里）。
        if self.tick % EVOLUTION_INTERVAL == 0 {
            self.evolve_step();
        }
    }

    pub fn energy_disp(&self) -> f64 {
        1.6 / (1.0 + (-self.energy / 4.0).exp())
    }

    pub fn to_json(&self) -> serde_json::Value {
        let e = &self.edges;
        let objects: Vec<serde_json::Value> = self.objects.iter().map(|o| {
            json!({"k": o.kind.key(), "x": o.x, "y": o.y, "temp": o.temp, "hard": o.hardness, "wet": o.wetness})
        }).collect();
        json!({
            "tick": self.tick,
            "generation": self.generation,
            "genome": {
                "metabolism_decay_raw": (self.genome.metabolism_decay_raw * 1000.0).round() / 1000.0,
                "instinct_threshold_raw": (self.genome.instinct_threshold_raw * 1000.0).round() / 1000.0,
                "generative_order_raw": self.genome.generative_order_raw,
            },
            "evolution": self.evolution_history.iter().map(|(g, f)| json!({"generation": g, "fitness": f})).collect::<Vec<_>>(),
            "energy": (self.energy * 1000.0).round() / 1000.0,
            "energy_disp": (self.energy_disp() * 1000.0).round() / 1000.0,
            "valence": (self.valence * 1000.0).round() / 1000.0,
            "arousal": (self.arousal * 1000.0).round() / 1000.0,
            "hunger": (self.hunger * 1000.0).round() / 1000.0,
            "thirst": (self.thirst * 1000.0).round() / 1000.0,
            "cold": (self.cold * 1000.0).round() / 1000.0,
            "x": (self.x * 1000.0).round() / 1000.0,
            "y": (self.y * 1000.0).round() / 1000.0,
            "dist": (self.dist * 1e4).round() / 1e4,
            "err": (self.dist * 1e4).round() / 1e4,
            "err_ref": 0.1,
            "F": ((self.hunger + self.thirst + self.cold) / 3.0 * 1e5).round() / 1e5,
            "accuracy": ((1.0 - (self.hunger + self.thirst + self.cold) / 3.0) * 1e5).round() / 1e5,
            "complexity": (self.arousal * 1e5).round() / 1e5,
            "D": (self.d * 1000.0).round() / 1000.0,
            "starving": self.energy <= 0.0,
            // 感官
            "seen": self.seen,
            "touching": self.touching,
            "touching_id": self.touching_id,
            "orient": match self.orient {
                Orientation::Avoid => "avoid",
                Orientation::Neutral => "neutral",
                Orientation::Approach => "approach",
            },
            "warmth": (self.feels_warmth * 1000.0).round() / 1000.0,
            "comfort": (self.feels_comfort * 1000.0).round() / 1000.0,
            // 情绪
            "fear": (self.fear * 1000.0).round() / 1000.0,
            "curiosity": (self.curiosity * 1000.0).round() / 1000.0,
            "surprise": (self.surprise * 1000.0).round() / 1000.0,
            "temp": (self.arousal * 1000.0).round() / 1000.0,
            "fid": (0.985f64 * 1000.0).round() / 1000.0,
            "seek": (self.hunger * 1000.0).round() / 1000.0,
            "novel": (self.curiosity * 1000.0).round() / 1000.0,
            "winner": if self.hunger > 0.4 { "s" } else { "c" },
            "eaten": self.eaten,
            "drank": self.drank,
            "rw_d": ((self.eaten + self.drank) as f64 * 0.1).min(3.0),
            "sigma": ((0.05 + 0.1 * self.arousal) * 1000.0).round() / 1000.0,
            "sigma_star": 0.05,
            "horizon": 8,
            "res_noise": (0.015f64 * 1000.0).round() / 1000.0,
            "mem_len": self.memory.len(),
            "objects": objects,
            "edges": {
                "E1": e.energy_to_resolution,
                "E2": e.energy_to_depth,
                "E3": e.energy_to_exploration,
                "E4": e.error_to_arousal,
                "E5": e.arousal_to_temperature,
                "E6": e.memory_to_prediction,
                "E7": e.valence_to_decision
            }
        })
    }

    pub fn set_edge(&mut self, id: &str, on: bool) -> bool {
        let e = &mut self.edges;
        match id {
            "E1" => e.energy_to_resolution = on,
            "E2" => e.energy_to_depth = on,
            "E3" => e.energy_to_exploration = on,
            "E4" => e.error_to_arousal = on,
            "E5" => e.arousal_to_temperature = on,
            "E6" => e.memory_to_prediction = on,
            "E7" => e.valence_to_decision = on,
            _ => return false,
        }
        true
    }
}

pub type Shared = Arc<Mutex<Sim>>;

pub fn spawn(sim: Shared) {
    std::thread::spawn(move || {
        let mut since_save = 0u32;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if let Ok(mut s) = sim.lock() {
                s.step();
                since_save += 1;
                if since_save >= 50 {
                    // 每 5 秒落一次盘：断电/重启后从这接着活
                    since_save = 0;
                    s.save();
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 方向 1 闭环杀线（隔离：全新 Associative、单 2D 身体、不经 Minecraft）：
    /// 把身体贴到食物上跑 N 步 → associative 学到「食物→正后果」；贴到石头 → 「石头→≈0」。
    #[test]
    fn closed_loop_learns_food_positive_rock_neutral() {
        // 食物：反复贴到最近的食物上，且强制饥饿——让「吃」真的满足需求（否则饥饿=0 时再吃无后果，
        // 学不出正 V，这正是「后果=需求满足」的正确语义）。
        let mut s = Sim::new(0xA7F3);
        for _ in 0..100 {
            if let Some((fx, fy)) = s
                .objects
                .iter()
                .find(|o| o.kind == ObjKind::Food)
                .map(|o| (o.x, o.y))
            {
                s.x = fx;
                s.y = fy;
            }
            s.hunger = 0.6; // 强制饥饿
            s.step();
        }
        let food_v = s.brain.associative.predict(ObjKind::Food.stimulus_id());
        assert!(food_v > 0.0, "食物应学出正 V，实际 {food_v}");

        // 石头：贴到石头上，无后果 → ≈0。
        let mut s2 = Sim::new(0xA7F3);
        for _ in 0..100 {
            if let Some((rx, ry)) = s2
                .objects
                .iter()
                .find(|o| o.kind == ObjKind::Rock)
                .map(|o| (o.x, o.y))
            {
                s2.x = rx;
                s2.y = ry;
            }
            s2.step();
        }
        let rock_v = s2.brain.associative.predict(ObjKind::Rock.stimulus_id());
        assert!(rock_v.abs() < 0.1, "石头应学出≈0，实际 {rock_v}");
    }

    /// 危险刺激杀线（C 完整版）：荆棘割伤 → 负后果 → associative 学成危险 → orient Avoid → 身体逃开。
    #[test]
    fn thorn_learns_danger_and_avoids() {
        let mut s = Sim::new(0xA7F3);
        for _ in 0..50 {
            if let Some((tx, ty)) = s
                .objects
                .iter()
                .find(|o| o.kind == ObjKind::Thorn)
                .map(|o| (o.x, o.y))
            {
                s.x = tx;
                s.y = ty;
            }
            // 无需求 → 无目标 → 停在荆棘旁反复割伤（确保每步都触发负后果）。
            s.hunger = 0.0;
            s.thirst = 0.0;
            s.cold = 0.0;
            s.step();
        }
        let thorn_v = s.brain.associative.predict(ObjKind::Thorn.stimulus_id());
        assert!(thorn_v < 0.0, "荆棘应学成负后果（危险），实际 {thorn_v}");
        assert_eq!(s.orient, Orientation::Avoid, "学到的危险应产出 Avoid");
    }

    /// 泛化预测进决策（codex 审计第 5 条）：学到的「荆棘(6)→危险」泛化到相近的新刺激(7)，
    /// 让身体的决策输入（read_orient）产出 Avoid——泛化改变行为，不是只算不用。
    #[test]
    fn generalization_changes_behavior() {
        let mut s = Sim::new(0xA7F3);
        // 学到「荆棘(6)→危险」。
        for _ in 0..50 {
            s.brain.learn(ObjKind::Thorn.stimulus_id(), -0.8);
        }
        // 精确 predict(7) 仍是 0（没学过），但 read_orient(7) 经泛化应 Avoid（决策消费了泛化）。
        assert_eq!(s.brain.associative.predict(7), 0.0, "精确预测未见过=0");
        assert_eq!(
            s.read_orient(7),
            Orientation::Avoid,
            "泛化应让相近新刺激(7)也 Avoid（泛化进决策）"
        );
    }

    /// 连续进化杀线：跑 > EVOLUTION_INTERVAL 步，进化循环自动触发至少一代（接进运行循环，非只在测试）。
    #[test]
    fn evolution_loop_runs_generations() {
        let mut s = Sim::new(0xA7F3);
        for _ in 0..(EVOLUTION_INTERVAL + 1) {
            s.step();
        }
        assert!(s.generation >= 1, "连续进化应至少跑了一代");
        assert!(!s.evolution_history.is_empty(), "进化历史应有记录");
    }
}
