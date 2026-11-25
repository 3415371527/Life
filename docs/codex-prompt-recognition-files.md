# 命题：AYANE 内容识别层数据化（识别文件 + 兼容文件），复刻车万女仆的 tag 机制

## 背景

车万女仆（Touhou Little Maid）识别原版/模组内容的方式（已查证 DeepWiki/TartaricAcid 仓库）：

- **不用硬编码**，用 Minecraft 的 **tag 系统**（`TagKey<Block/Item/EntityType>`），Forge 数据生成产出 `data/<ns>/tags/{blocks,items,entity_types}/*.json`。
- **模组兼容用 optional tag**：`addOptional`/`addOptionalTag` 按 `namespace:path` 引用别的模组内容（Farmer's Delight、Create 等），**无硬依赖**，别的模组/数据包可直接扩 tag、不用改代码。
- 行为 tag 例：`MAID_AVOID_BLOCK`（危险方块）、`MAID_TAMED_ITEM`（可喂食）、`MAID_EAT_BLOCKLIST_ITEM`。

AYANE 的 MC 身体（her.js / mineflayer，vanilla 1.20.1）当前识别是**散装硬编码**：

- `HOSTILE_MOBS`/`PASSIVE_MOBS` 两个 Set（硬编码名字）。
- `isWater`/`isLava`（`b.name==='water'`）、`findNearestBlock(['_log'])` 后缀匹配、`farmOnce` crops 数组、`findNearbyEntity(['sheep'])` 子串匹配、`equipToolFor` 里 `_log→_axe`/`ore→_pickaxe` 散落。

## 命题

把识别层数据化：新建 **识别文件**（vanilla tag）+ **兼容文件**（mod optional tag），her.js 载入后统一走 tag 匹配器，替换全部散装硬编码，复刻 TLM 的「tag + optional tag」机制。

## 设计（请审）

1. **两个 JSON 数据文件**（放 `minecraft/bot/`）：
   - `recognition.json`（识别文件=vanilla tag）：`tag → { names:[...], suffixes:[...] }`。
     names=精确名（短名，`minecraft:` 隐含）；suffixes=命名规范正则化的模式（`_log`/`_ore`/`_axe`/`_pickaxe`）。
     tag 集：`mob_hostile`/`mob_passive`/`mob_shearable`/`mob_milkable`/`block_log`/`block_wood`/`block_crop`/`block_water`/`block_lava`/`block_fire`/`block_ore`/`block_stone`/`tool_axe`/`tool_pickaxe`。
   - `compat.json`（兼容文件=optional tag）：同 schema，放模组 `namespace:path` 条目（如 `"block_log": {"names":["biomesoplenty:fir_log"]}`、`"mob_hostile": {"names":["iceandfire:fire_dragon"]}`）。当前 vanilla 服务器为空脚手架 + 注释示例，留作模组接入点。

2. **命名空间归一**：匹配时 `namespace:path → path`（取 `:` 后段、小写），再对 path 做精确/suffix 匹配。这样 vanilla `oak_log` 与模组 `biomesoplenty:fir_log`（归一为 `fir_log`）都命中 `_log`。

3. **合并**：载入时 `compat` 覆盖/扩 `recognition`（同 tag 合并 names+suffixes），之后只读内存 tag 匹配器。

4. **替换点**（her.js）：`HOSTILE_MOBS`/`PASSIVE_MOBS` 两个 Set、`isWater`/`isLava`、`findNearestBlock(suffixes)` 改成按 tag 名、`farmOnce` crops、`findNearbyEntity(['sheep'/'cow'])` 改用 `mob_shearable`/`mob_milkable`、`equipToolFor` 改用 `tool_axe`/`tool_pickaxe` + `block_log`/`block_ore`。
   **保留**：`mcData.foodsArray`（食物本已数据驱动）、`mcData.itemsByName`（合成）。

5. **诚实口径**：mineflayer 在 vanilla 服务器只见 vanilla 短名；模组 `namespace:name` 识别是前向兼容（同 TLM optional tag 无硬依赖），需服务端有对应内容 + mineflayer 暴露该名字时才生效。这一点在文件头注释写明。

## 杀线（客观数字）

- K1：her.js 里不再有 `HOSTILE_MOBS`/`PASSIVE_MOBS`/`isWater`/`isLava` 的硬编码名字，全部走 tag 匹配器（grep 验证）。
- K2：`node --check` 绿 + 实测 bot 正常跑（`get` 返回 alive、活动由 Rust 动作驱动）。
- K3：识别正确性：喂 tag 匹配器一组样例（`oak_log`→log、`biomesoplenty:fir_log`→log、`zombie`→hostile、`sheep`→shearable、`water`→water），全对。

## 请裁决

- 命题本身（数据化 vs 继续散装硬编码）方向对不对？
- schema `{names,suffixes}` 是否过度设计？还是该纯数组 + 约定（`_x`=后缀、`ns:x`=模组）？
- 命名空间归一 `→path` 会误伤吗（如 `minecraft:water` 与某模组 `foo:water` 语义不同的情况）？
- 识别文件该不该从 mcData 自动生成，还是手维护 vanilla 条目？

给 VERDICT=PASS/FAIL + 每条一句话理由。
