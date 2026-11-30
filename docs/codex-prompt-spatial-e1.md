你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

项目「可进化大脑」走「空间轴（B-EVALUATOR）」：证「脑（BUE 自底向上枚举搜索 + MDL 压缩）能从**无语义几何原语**里**发现**复合空间抽象 `placeable`」，而不是手写第 5 个原语。这是 codex `spatial-evolvable-route` 里判「最高上限」但之前零实现的 E1（组件闸）。E2（世界消费）/E3（烧蚀）后续。

probe 是零依赖 Rust crate（`D:\game\game\Life\eval\probe`），life crate（`D:\game\game\Life`）是世界侧。本轮落地 E1 + 契约 v3，两侧全绿（probe 34 绿+1 ignored，life 254 绿）。

# 我的方案（关键源码，供你逐条审）

## 1. 独立 oracle（真实 MC 2D 放置规则，不复用 DSL 谓词当标签）

```rust
// placeable(g,t)：空 ∧ 至少一个 4-邻居被实体块占用（贴面放置）。
pub fn placeable_oracle(grid: &BTreeSet<(i64, i64)>, target: (i64, i64)) -> bool {
    if grid.contains(&target) { return false; } // 被占 → 不可放
    [(1,0),(-1,0),(0,1),(0,-1)].iter()
        .any(|(dx,dz)| grid.contains(&(target.0+dx, target.1+dz)))
}
```

## 2. 任务族：两个贴面块 + 定向杀解 held_out

```rust
// grid = {B1=(bx,bz), B2=(bx+1,bz)}（两个贴面块，B2 是 B1 东邻）
let support_west = (bx-1,bz);          // 空，西邻 B1 → 1
let support_east = (bx+2,bz);          // 空，东邻 B2 → 1
let floating    = (bx,bz+2);           // 空，无支撑 → 0（杀「只查占用」）
let occupied_with_support = (bx,bz);   // 被占 B1，且有被占邻居 B2 → 0（杀「只查有支撑」）
let support_north = (bx,bz-1);         // 空，北邻 B1 → 1
// examples = [support_west(1), support_east(1), floating(0)]
// held_out = [occupied_with_support(0), support_north(1)]
```

## 3. BUE 空间精简 + 专用小宇宙

```rust
// PrimSet::Spatial：and/or/lt + occupied(List,List)->Int + fold(Func(Int,List)->Int,Int,List) + neighbors4(List)->List
// 专用小宇宙（治 OOM）：
fn build_universe_spatial(task) -> Universe {
    let ints = vec![Value::Int(0), Value::Int(1)]; // occupied/lt/and/or/fold 初值全落在 0/1
    // lists = spec 里出现的坐标 [x,z] + 它们的 neighbors4 闭包（fold 元素 n 的真实取值域）
}
```

## 4. E1 测试断言

```rust
let sol = bue::synthesize_spatial(&tasks[0], 16).expect("BUE 应合成 placeable");
assert_eq!(sol.size(), 14, "placeable 真最小 size 14，实得 {}", pretty(&sol));
assert!(solves(&sol, &tasks[0]));
// 然后 compress_report([sol.clone(), sol.clone()]) → 提取出 placeable，断言 savings>0 / uses>=2 / distinct_tasks>=2 / !is_alias
```

**BUE 搜出的 size 14 解**：`lt(occupied(g,t), fold(λ(acc,n).or(acc,occupied(g,n)), 0, neighbors4(t)))`
（可读参考解是 size 16：`and(lt(occupied(g,t),1), fold(...))`。搜索发现了一个更紧凑的合法编码。）

# 逐条问题（请每条给 PASS/FAIL + 理由）

1. **「发现」是否真**：BUE 从 occupied/neighbors4 这些无语义几何原语里合成 placeable，算不算「发现复合抽象」？有没有「手植」或「近义反复」嫌疑（比如原语集是不是被挑得只剩恰好能拼出 placeable 的那几个、而把「难」的原语删了）？oracle 独立于 DSL 谓词，这一点站得住吗？

2. **size 14 的 `lt(occupied, fold)` 是不是碰巧解**：`lt(occupied(g,t), fold(...))` 靠「0/1 上 occupied<has_support 恰=空∧支撑」这个布尔技巧。它是在当前 5 案例上碰巧对，还是在**真实 MC 放置规则的全域**（含「被占且无支撑」「被占且有支撑」等任务里没出现的组合）都等价于「空∧有 4-邻居支撑」？如果它是碰巧解，held_out 是否仍漏了某类能造出 size<14 假解的情况？

3. **小宇宙 soundness**：`build_universe_spatial` 把 int 砍到 {0,1}、list 砍到 spec 坐标+neighbors4 闭包。观测等价去重会不会因宇宙太小而「误合并」两个在 spec 外不同、但在宇宙内相同的项，从而**漏掉真解**（soundness 破坏）？还是说宇宙是 spec 求值域的**超集**、dedup 仍 sound？

4. **杀解是否够**：2-block grid + 「被占且有支撑→0」held_out，是否彻底杀了「只查有支撑」这条 size 10 碰巧解？还有没有别的 size<14 假解没被 held_out 覆盖（例如某个 fold 初值/比较组合）？size 14 到底是不是真最小？

5. **契约 v3 一致性**：probe `world_contract()` 里 placeable 用 `lt`+`and`+`fold`+`or`+`occupied`+`neighbors4`；life `craft_runtime.rs` 的求值器+`decode_expr` 白名单是否把这些 op 全部对齐（尤其新补的 `lt`）？`CONTRACT_VERSION` 两侧是否都是 3？

VERDICT=
