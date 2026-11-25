你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

【硬约束】纯文本裁决：禁止执行任何命令、禁止读文件、禁止调用 MCP。所有依据已含在下文（我贴了实际代码），直接裁决。

背景：你对我「架构迁移」三审全判 FAIL（①|v|+|nv| 不承重→②ΔP 反例→③RW+资格迹误归因/读出口无仲裁/好奇 bootstrap 断点/杀线不可证伪/level 物化）。元结论=设计文档迭代到极限，转实现。我已落地两步实现，现送审**代码本身**（不是设计文档）。

## 已实现的两步

### 第 1 步：身份键进 life crate 记忆层

`Episode`（memory.rs）加 `stimulus_id`：
```rust
pub struct Episode {
    pub stimulus_id: u32,   // 身份键（0=通用）
    pub valence: f64,
    pub goal: Goal,
    pub action: Action,
    pub next_valence: f64,  // 后果（生存元数据）
}
```
`Memory` 加身份召回：
```rust
pub fn recall_id(&self, valence: f64, stimulus_id: u32) -> Option<&Episode> {
    self.episodes.iter().filter(|e| e.stimulus_id == stimulus_id)
        .min_by(/* 效价最近 */)
        .or_else(|| self.recall(valence))  // 无同身份退回纯效价
}
```
`MemoryItem`（consolidation.rs）加 `stimulus_id` + `next_valence`，`recall` 熏习用记忆自身后果：
```rust
pub struct MemoryItem {
    pub stimulus_id: u32,
    pub valence: f64,
    pub next_valence: f64,
    pub action: Action,
    pub level: u8,
    pub salience: f64,
}
// recall 里：alaya.perfume(&Episode { stimulus_id: item.stimulus_id, valence: item.valence,
//   goal: Homeostasis, action: item.action, next_valence: item.next_valence })
```
测试（全绿，211 测试 0 失败）：
```rust
fn identity_distinguishes_stimuli() {  // consolidation：摸石头≠摸树
    let mut rock = MemoryItem::new(1, 0.0, Action::Explore, 0.0);
    let mut tree = MemoryItem::new(2, 0.0, Action::Explore, 0.0);
    for _ in 0..10 { c.recall(&mut rock, 0.0); }
    assert_eq!(rock.level, 3); assert_eq!(tree.level, 0);  // 树不被想起
}
fn recall_id_distinguishes_stimuli() {  // memory：按身份召回
    // 同效价同动作，stimulus_id 1 vs 2，recall_id(0.0,1) 命中 1，recall_id(0.0,2) 命中 2
}
```

### 第 2 步：身份接进身体边界（observatory）

`ObjKind::stimulus_id()`（Food=1/Water=2/Rock=3/Tree=4/Light=5），`Sim.touching_id` 随触碰设置，记忆 JSON 写 `stimulus_id` 字段（吃=1/喝=2/摸=touching_id/开心=0/聊天=0）。

## 逐条裁决（针对实现，不放水）

1. **身份 vs 评价坍缩（你三审反复点名 v1④/v2②/v3④）到底堵没堵？** `stimulus_id` 是加进 `Episode`/`MemoryItem` 了，但 `alaya.perfume` 的键仍是 `(valence-bucket × action)`，**不读 stimulus_id**。所以身份进了快记忆，但**在 alaya 边界被丢掉**——这是不是又是你说的「把缺陷改名叫特性」（「alaya 低维压缩=故意丢身份」）？快记忆有身份、alaya 没身份，这个分层在「是哪个刺激预测后果」这个判别任务上到底成不成立？

2. **`recall_id` 的 `.or_else(|| self.recall(valence))` 回退**：无同身份记忆时退回纯效价最近邻，会不会在身份缺失时又坍缩回「摸石头=摸树」？这个回退是诚实的兜底，还是把身份可分的保证偷偷撤了？

3. **身体边界映射**：`ObjKind::stimulus_id` 用 enum 顺序硬编码 1..5，`main.rs` 里又独立写了 `STIM_FOOD=1/STIM_WATER=2` 两个常量。这两处**没有共享单一事实源**（一个改一个不改就漂移），会不会埋下「身份键漂移、跨运行不可累积」的坑（这正是你一审④点的「映射必须跨运行确定」）？

4. **身份目前只是「存」没被「用」**：`stimulus_id` 写进了 JSON 和 Episode，但**没有任何读出口按身份召回去改变行为**（mind.rs 的 memory 调制仍是 `.any(|e| action==Explore && valence<0)`，不看身份）。这是否意味着「身份 vs 评价」在行为层仍是死的、只是加了字段没加机制？

5. 整体：这两步实现是**真堵住了身份坍缩**，还是**换了个地方继续坍缩/继续存而不读**？

末行 VERDICT=PASS/FAIL。
