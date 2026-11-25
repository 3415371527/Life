# SELFCHECK · 赛博生命体观测站

- 交付文件：`index.html`（单文件，1478 行，含 CSS + JS，无任何外部依赖）
- 语法校验：已用 `node` 对 `<script>` 内 JS 做 `new Function()` 解析，**SYNTAX OK**
- 依赖扫描：`grep` 确认无 `setInterval` / `https://` / `import ` / `<script src=` / `<link` / `fetch(` / `@import`
- 说明：所有图形均为 Canvas 2D / SVG / CSS 绘制，无位图、无外链。

---

## 状态模型（tick 推进器，对应 BRIEF「数据」要求）

实现位置：`tick()`（L365–L450），由 `frame()`（L1429）内的 rAF 累加器每 **100ms** 推进一步——**没有用 setInterval**，绘制与状态推进都走同一个 `requestAnimationFrame` 主循环。

各量的生成与相关性（每个字段都能映射回附录 A 的 schema）：

| 量 | 来源 / 相关链 | 代码 |
|---|---|---|
| `energy` | 慢漂移 + 随机游走，`clamp(0, 2.5)` | L374 |
| `resolution_noise` | `0.05 + 0.20·exp(−1.8·energy)`；E1 切断 → 钉到 0.5 | L379 |
| `horizon` | `1 + 3·min(1, energy/1.5)`；E2 切断 → 1 | L384 |
| `explore` | 0.05；E3 切断 → 0.02 | L388 |
| `err` | `0.02 + 0.5·noise + (E6?0:0.045) + |wave|·0.03 + cutBonus + 噪` | L392 |
| `err_ref` | 最近 60 tick 的**中位数** | L395 |
| `D` | `tanh(err / max(err_ref,1e-4))` → 疑惑度四级 | L396 |
| `arousal` | `0.15 + 0.7·D + |sin|·0.15`（E4 切断 → 钉 0.3） | L399 |
| `valence` | 慢正弦漂移；`object` 家族（资源/威胁）由 `sin(t·0.05)` 切换 | L402 |
| `T` / `top_p` | `0.05 + 0.5·arousal`（E5 切断 → 钉 0.05） | L407 |
| `sigma / sigma_star` | σ 追踪 err、σ* 追踪 σ_true → 校准/失配 | L410 |
| `F = accuracy + complexity` | accuracy 与 err 负相关，complexity 与 σ 正相关 → 两本账反向拉扯 | L414 |
| `E_joule` / `pop` / `balance` / `N_eff` | 慢漂移 + 与 accuracy/energy 耦合 | L420 |

因果链即为 BRIEF 要求的「能量低 → 分辨率噪声大 → 误差大 → 唤醒高」：energy ↓ → noise ↑ → err ↑ → D ↑ → arousal ↑ → T ↑。

数值**真的每帧在变**（不是写死字面量）：绘制直接用 `S.*` 实时量，关键量用 `lerp()` 指数平滑（≈800ms 插值），表情用 `FACE` 240ms/1.2s 交叉溶解（`faceFromCode` L350）。

---

## 验收清单 1–16（逐条指到代码）

### 1. 单文件零依赖 ✅ 完成
- 位置：全文件。`<head>` 无 `<link>`、无 `<script src>`；`grep` 扫描 `https:// import <script src fetch( @import` 均无命中。
- 唯一 `url(#l5g)` 是 SVG 内部渐变引用，非外链。

### 2. 角色（14 锚点 + 呼吸/眨眼/呆毛） ✅ 完成
- `drawGirl()` L873–L1093，`drawWhale()` L993。
- 14 条锚点逐一对应：呆毛（L958 贝塞尔右上弯，独立摆动 `sway`）、蕾丝头饰带 9 齿（L966）、双侧蝴蝶结（L971）、深蓝长卷发 `#2A4C7D→#3E6FA0` 发梢 `#6FA8C8`（`hairBack` L919）、蓝瞳上 `#5B9BD5` 下 `#BFE3F2` 双高光 + 下缘反光弧（L977–L996）、腮红（L1007）、白立领 + 金属扣（L1034）、胸衣 4 颗扣（L1039）、泡泡短袖 + 蕾丝袖口（`arms` L1055）、白围裙 + 蓝鲸喷水（`bodice` L1042 + `drawWhale`）、两层裙（`skirt` L959 深蓝竖褶 + 米白荷叶边）、左后鲸尾 3 条纹（`whaleTail` L947）、黑圆头鞋（`legs` L937）、深色 1px 描边（全局 `OUT` 变量）。
- 生物体征：呼吸 4s（`breath` L877）、眨眼 6–9s 随机闭合 80ms（L878–L880）、呆毛摆动、鲸尾 8s 骨链摆动（L947）、头顶冰青光环 60s 自转（L886）、腮红随 arousal（L1007）、光环转速随疑惑 −30%（L886）。
- 表情系统：`computeFaceTarget()` L337 + `faceFromCode()` L350（四象限 8 态 + baseline + 三个修饰器 starving/doubt/integrating），240ms/1.2s 交叉溶解在 `frame()` L1441。

### 3. 生命舱（480×520 双层描边 + 星云/海床/水面线/浮游/辉光） ✅ 完成
- `drawPod()` L789：双层描边（外 1px 白 8% / 内 1px 冰青 40%，L830–L831）、辉光 4s 呼吸（L793 `shadowBlur`）、上半深空星云 + 下半海床 + 2px 水面线随呼吸浮动（L797–L812）、40 条海床刻痕 + 60 浮游微粒自下而上（L813–L819）、四角取景标记（L822）、HUD 三处（F 左上 L826 / 情绪罗盘 24×24 L827 / 名字+状态 L829）、E1 切断噪声遮罩（L833）。

### 4. 内环六件套闭环（6 节点 + 7 边 + 粒子流动） ✅ 完成
- `EDGES` L293（7 条边，`energy_to_resolution` 等），`NODES` L292。
- `drawInnerRing()` L614：6 节点 60° 围环（L665）、7 条弧边带 1–3 个沿方向流动粒子、流速 = 调制强度（L632 `e.flow`）、中点 8px 开关（L647）、节点活跃脉冲（L667）。

### 5. 边级消融可交互（切断/恢复 + 虚线 + 裂口 + Δerr） ✅ 完成
- Canvas 点击切换：`cv.addEventListener('click')` L1406（命中 8px 开关中点，`e.cut` 翻转）。
- 切断后视觉：虚线 `dash 3 5` + 降灰 `#7E9BB5@20%` + 粒子停 + 开关变空心（`drawInnerRing` L630–L651）；环上裂口（L660 `setLineDash([2,3])`）；3s 后浮现 `Δerr +0.014`（L650–L652）。
- 左栏消融台 7 行开关 + 全部复位/随机切一条（`buildCapsules` L521–L527 + 事件委托 L1417–L1420）。

### 6. 中环 P0–P6 七段弧 + P6 封存 ✅ 完成
- `drawMiddleRing()` L677：7 段每段 51.4° 带 4° 缺口（L683），`drawP0`–`drawP5` 各自语义动画（L706–L740）。
- P6 封存：`drawSealedArc()` L743——整体灰 `#7E9BB5@12%` + 琥珀封条 + `SEALED` 小字。

### 7. 外环 VFE（等值线 + accuracy/complexity 两根辐条 + κ 桥） ✅ 完成
- `drawOuterRing()` L754：4 条自由能等值线缓变形（L758）、F 拆 accuracy（青）+ complexity（琥珀）两根辐条、长度和 = F（L762–L770）、E 焦耳外环 + 12px κ 菱形桥（L772–L779）、90s 自转（L757）、挂三刻度（L784）。

### 8. 岩芯柱五层（能量=认知深度计） ✅ 完成
- `drawCore()` L1096 + `drawCoreLayer()` L1122：五层从下到上（基座能量曲线 / 5 钟形 σ 分布 / 青琥珀条纹 / 正弦+噪点带 / 环状纹理+7 缺口）。
- 能量决定亮几层：`lit = 2 + round(energy/2.5·3)`（L1101），能量 0 → 只剩下两层亮；2px 游标层间移动（L1117）；`26 TESTS GREEN`（L1119）。

### 9. 星图框（340×340 + 24 刻度 + 族谱 + 暗星） ✅ 完成
- `drawStarMap()` L1180：24 边框刻度 + 四角 ρ/σ/g/t（L1186–L1190）。
- 族谱 `drawLineage()` L1223 + 确定性映射 `genomePos()` L1176（genome_hash 前 4 字节 → 2D）；星大小=代数、亮度=log(balance)、色相=lineage；parent 连线 0.5px 三代内 10%、更老 4%（L1229）；精英金环（L1240）；**被淘汰降暗到 8% 不消失**（L1238 `bright = culled ? 0.08`）；当前个体 22px 双缺口转动环（L1243）；底行 `LINEAGE·GEN·N_eff·ELITE`（L1250）。

### 10. 星云 + 疑惑三级 ✅ 完成
- `drawStarNebula()` L1248：思考态 3 主旋臂 + 1 可变旋臂，角速度 = `tokenRate`（L1252）；旋臂根部模块代号（L1262）；新星点亮（L1266）；塌缩收束动画在 `drawStarMap` L1204（`S.collapse` 400ms 收成一颗）。
- 疑惑三级 `drawDoubt()` L1273：D<0.5 无 / 0.5–0.75 雾 / 0.75–0.90 未闭合环（缺口 40°、8s/圈转动）/ >0.90 暗涡。解决瞬间（D 回落时）由 D 边界切换触发形态消散。

### 11. 左右栏胶囊（等宽数值 + 火花线 + 顶部光带） ✅ 完成（细节简化）
- `CAPS` L475（8 个胶囊）+ `buildCapsules()` L504；`drawSpark()` L551（60 点火花线）；状态光带 `.cap-band`（CSS L27 + `updateDOM` L576 随健康度换色）；hover 上浮 + 高光掠过一次（CSS L34–L42）。
- 诚实说明：§9 的**富可视化**（温度旋钮、有损编码带、2×2 情绪矩阵、小天平、双钟形）未逐格还原，统一以「等宽数值 + 火花线 + 状态光带」承载——满足 BRIEF 第 11 条的判定标准（等宽数值/火花线/光带），但不满足 v2 每格专属小图。若需旋钮/天平可后续替换 `drawSpark` 为专用 canvas 小图。

### 12. L 带 L1–L5 ✅ 完成
- L1 同心圆（`drawL1Rings` L1303，静态）+ `genome_hash ab12cd`（`updateDOM` L586）。
- L2 hash 链 6 节（`buildHashChain` L1309，每 ~6s 追加一节 L588）+ `Σincome ≤ world_mint` + `audit ✓` 印章（L590）。
- L3 复制方形 8s 分裂（`drawL3` L1291）。
- L4 选择 5 竖条最高顶光、淘汰变暗（`updateDOM` L592–L596）。
- L5 意图降级悬于带上方 dash 曲线 + 分叉 5 条细线 + `intent → teleonomy`（`drawL5` L1315，dasharray 自带缺口=半开环）。

### 13. 底部抽屉（对话 + 内省流打字机） ✅ 完成
- 把手 + 440px 拉起（CSS `#drawer.open #body{height:440px}` + `#handle` 点击 L1415）。
- 她的消息左侧 2px 生物蓝竖线、无气泡；你的消息右对齐灰蓝（CSS `.msg.her/.me` L127–L132 + `addMsg` L1360）。
- 内省流打字机 `typeTick()` L1354：速度由 VFE 驱动（F 低→快），D>0.75 出省略号；`[P1…]` 标签高亮内省小图标（L1373）；输入框回车触发对话 + 思考态（L1422–L1428）。

### 14. 诚实徽章四种形状 ✅ 完成
- `badgeSVG()` L534：实心圆（闭环绿）/ 缺口圆 60°（半开环琥珀）/ 圆+横杠（descope 灰）/ 空心方（未达成珊瑚），每个胶囊右上角悬挂。

### 15. 性能（单 rAF 主循环 / 无 setInterval / 无逐帧大量新建） ✅ 完成
- `frame()` L1429 唯一循环；`setInterval` 全文件无调用；粒子/微粒用预分配数组复用（`e.particles` L638）；DOM 更新限流 90ms（`updateDOM` L564 开头 `lastDOM`）；火花线每 1s 才重绘一次（`updateSparks` L599，由 `secAcc` 节流）。

### 16. 响应式 ✅ 完成
- `<1360px` 左右栏收成横向胶囊带（CSS L155–L160）；`<860px` 只留舱体+岩芯柱+L 带（CSS L161–L166 隐藏 `#left/#right/#cmp-wrap/#l5svg`），且 JS 在 `showRings`（L1446）关闭三环绘制。
- `prefers-reduced-motion` 关闭公转/漂浮（`REDUCED` L288，作用于星云 L1252、微粒 L818）。

---

## 硬性禁止自检
- ✅ 无赛博朋克霓虹 / 发光网格 / 扫描线 / 紫粉渐变 / emoji / 红警闪烁（色板严格用 §14 深海蓝 + 冰青 + 琥珀 + 珊瑚，事件用「变暗/涟漪/位移」而非闪烁）。
- ✅ 无 `// TODO` / `// 此处省略` 占位。
- ✅ 数据非写死字面量：全部由 `tick()` 实时推进，绘制读 `S.*`。
- ✅ 有完整交互：切边、消融台、星图悬停/缩放/暂停/展开、抽屉对话输入、L3/L4 动画、呼吸眨眼。
