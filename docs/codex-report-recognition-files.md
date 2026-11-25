**VERDICT=PASS**（附一处必改：namespace 归一不能对「精确名」生效）。

- **命题方向：对。** 数据化识别 + optional tag 接入点与 TLM 机制同构，能同时消灭散装硬编码并给模组留出无硬依赖的扩展口。
- **schema：不算过度设计。** `{names,suffixes}` 比纯数组 + `_x`/`ns:x` 约定更自文档、更少魔法解析，代价只是多一层结构，值得保留。
- **命名空间归一：会误伤。** `foo:water` 会被归一成 `water` 命中 `minecraft:water`，所以归一应只用于 suffix 规则（`_log`/`_ore`），精确名必须保留 `namespace:path` 全名。
- **识别文件来源：手维护。** mcData 拿不到 hostile/passive/shearable/milkable 这类行为语义，自动生成会引入错误；vanilla 条目小而稳定，手维护最稳，可考虑从 mcData 一次性播种再人工审一遍。

如需，我可以按这个方案直接落地 `recognition.json`/`compat.json` + `her.js` 匹配器，并跑 `node --check` 与样例断言验证 K1/K3。