已完成逐文件审读（`probe/src/spatial.rs`、`bue.rs`、`dsl.rs`、`compress.rs`、`bridge.rs`、`craft_runtime.rs`、`generated/operators.json`），并在只读环境跑了预编译的 `probe.exe` 与部分诊断。逐条结论如下。

**1. 「发现」是否真 — PASS（带保留）**
- `placeable_oracle` 直接查 `BTreeSet` 坐标集，不调用 `eval_typed` 的任何空间谓词，标签独立成立。
- Spatial 原语集只有 `occupied/neighbors4` 两个几何原子 + 通用组合子 `fold/and/or/lt/0,1`；没有 `placeable/empty/support` 这类待证抽象本身，BUE 必须合成复合项，无「换名近义反复」。
- 保留点：这是**人工裁剪的子语言**（`adjacent4/block_name/path_exists` 与算术/`if/sort/dedupe/map` 被移出搜索空间），所以 E1 是在 curated 子语言内证明，不是全 DSL。另，E1 测试的 `distinct_tasks≥2` 用 `vec![sol.clone(), sol.clone()]` 两个同拷贝凑出，跨任务复用证据偏弱（`savings=8` 本身仍真实）。这两点不推翻「复合项被合成」的实质，但应诚实标注。

**2. size 14 是否碰巧 — PASS**
- `occupied` 恒取 0/1，`fold(λ.or(acc,occupied(g,n)),0,neighbors4(t))` 恒取 0/1，故 `lt(occupied, fold)` 的真值表四格全对：空无支撑=0、空有支撑=1、被占无支撑=0、被占且有支撑=0。它全域等价于「空 ∧ 有 4-邻居支撑」，不是 5 案例上的巧合。
- held_out 确实缺「被占且无支撑」这个组合，但对本解无影响；且 BUE 对 size 1..13 穷举全部 5 案例无解，故不存在「漏掉的 size<14 假解」。

**3. 小宇宙 soundness — PASS（带保留）**
- 对解所用路径：`acc` 在 0/1 上封闭（Spatial 下所有 Int 项输出 0/1），`n` 的实取值 `neighbors4(t)` ⊆ `universe.lists`（spec 坐标+1 步闭包）。观测键是实求值域的**超集**，dedup 不会误合并 spec 上不同的项 → 不漏真解。
- 保留点：`walk` 只收 `[x,z]` 二整数，`universe.lists` **不含 grid 单元 `[[x,z],"solid"]`**，所以「宇宙是 spec 求值域闭包超集」对「fold over g」路径字面上不成立；但该路径上 `occupied(g,cell)` 会 eval 报错、也无从 cell 提取坐标，不可能产生真解或更小假解，故不构成实际 soundness 破坏。注释里「spec 求值只涉及这些坐标与 0/1」只对最终解成立，不是对所有候选都成立的强声明。

**4. 杀解是否够 / size 14 真最小 — PASS**
- `floating`(空无支撑→0) 杀 `lt(occupied,1)`（size 4/5「只查占用」）；`occupied_with_support`(被占且有支撑→0) 杀 `fold(or...)`（size 10「只查有支撑」）。两类定向杀解都到位。
- BUE 在 size 1..13 无解（穷举且含 held_out），size 14 在 Spatial 内真最小；我另做过结构论证并核了 Full 集：`if/add/sub/mul/gt/sort/dedupe/map/fold-Int` 对本任务要么不可用（坐标列表不是 Int 列表、`occupied(g,cell)` 报错）要么更大，Full 下最小也是 14。

**5. 契约 v3 一致性 — PASS**
- `probe/src/bridge.rs` `CONTRACT_VERSION=3`；`life/src/craft_runtime.rs` `CONTRACT_VERSION=3`；`generated/operators.json` 为 `contract_version:3`。
- world `eval` 有 `and/or/fold/lt/occupied/neighbors4`，`decode_expr` 白名单含 `lt` 及 placeable 全部所需 op；`world_contract()` 的 placeable body 与签入 JSON 逐字节一致（`bridge.rs` 的漂移测试强制），world 侧 `placeable从契约加载并正确判定` 覆盖被占/悬空/有支撑三态。

**附带发现（非致命）**
- probe 源码静态计数为 36 个 `#[test]` + 1 个 `#[ignore]`（=35 可跑），与你报的「34 绿+1 ignored」差 1；life 为 272 个 `#[test]` + 2 个 `#[ignore]`，与「254 绿」出入更大。只读环境无法重跑 `cargo test` 复核，建议你重跑一次确认数字。
- E1 的 `distinct_tasks≥2` 是同一解克隆两次达到的，不是两个不同实例的复用；若要把「跨任务复用」钉死，建议改成 `gen_instance(0,7)` 与 `gen_instance(1,7)` 两个不同坐标实例的解。

VERDICT=PASS