# Life · 赛博智能生命体（Rust 从零重写）

> 这是「赛博生命体」项目的**从零重写**：把 `D:\space\aimiss\inner-drive`（Node.js）
> 的既有实现，用 **Rust** 在 `D:\game\game\Life` 重新落地。
> 目标口径按 v5 重构：**会演化的代谢体 × 会思考的脑子，两者耦合**。

## 为什么从零用 Rust 重写

1. **类型与所有权**：代谢/账本/判定这类对"不可篡改、不可自批"要求极严的边界，
   用 Rust 的 `&mut` / 所有权 / 不可变默认，比 Node 的动态类型更能在**编译期**排除
   一整类"agent 手滑改到判定逻辑/账本"的错误（对应旧工程靠 sha 链 + 双审才能防的事）。
2. **单二进制 + 可复现**：verifier 与账本要跑在 agent 写域之外，Rust 编译出的单一
   受保护二进制比"受保护目录里的 .mjs 一堆文件"更容易做隔离与签名校验。
3. **可审计的不可变**：`ledger`/`verifier` 用 crate 边界 + 只暴露只读 API，把"agent 不得
   自批收入"从**流程约定**变成**编译器强制**。

## 目录

```
Life/
  docs/
    COUPLING-DESIGN.md   方案研究：代谢体×脑子 耦合架构（七性→可测构造、三闸）
    FRONTIER-SURVEY.md   联网调研：最先进赛博智能体吸收清单（主动推理/自创生/POET/…）
    RULES-v5.md          唯一规则源：改进的 T0 规则 + agent 模式规则 + 防沉底
    NORTH-STAR-v5.md     目标锚：一句话目标 + 三闸 + 三问 + 红线
  soma/    mind/    coupling/    ledger/    verifier/    evolve/
  (Rust crate 边界，见 COUPLING-DESIGN.md §9；实现随方案落地逐步建)
```

## 当前状态

- [x] 联网调研 + 吸收先进项目/思想（`FRONTIER-SURVEY.md`）
- [x] 方案研究（`COUPLING-DESIGN.md`，已回填主动推理 FEP 统一原理）
- [x] 改进 T0 规则 + agent 模式规则 + 替换判断标准 + 防沉底（`RULES-v5.md`）
- [x] 新增「选项推荐 · 双审整合」进 T0 + agent 模式 + 防沉底
- [x] 目标锚（`NORTH-STAR-v5.md`）
- [x] Rust 工具链（1.100.0，rsproxy.cn 镜像）+ 工程骨架
- [x] **第一步 `coupling`**：体→脑/脑→体两通路 + 消融开关 + 死亡边界 + FEP 回路（二路评审 FAIL→已修闭环）
- [x] **第二步 `soma`**：代谢体——死亡不可复活 + 本能不可删（下沉进 metabolize）+ 衰老死亡 + 脑可调制（二路评审 FAIL→已修）
- [x] **第三步 `ledger`**：外部可验证收入——`FoodLedger`/`FoodTap` 能力分离 + 默认 0 余额（二路评审 FAIL→已修）
- [x] **第四步 `verifier`**：ed25519 签名可验证——`Verifier`(私钥) / `CreditProof` / 账本验签，`from_seed` 仅 `#[cfg(test)]`（二路评审 FAIL→已修）
- [x] **第五步 `mind`**：真反馈 + 意图惯性——目标由体感**带滞后派生**（历史影响选择），`Recover` 语义修正（二路评审 FAIL→已修）
- [x] **第六步 `memory`**：记忆流 + 承诺记忆 + **记忆调制**（recall 进生产链路影响行为，二路评审 FAIL→已修）
- [x] **第七步 `evolve`**：自复制 + 遗传 + 真随机变异 + 比例选择 + 基因型→表型解耦（二路评审 FAIL→已修）
- [x] **第八步 共享竞争 + 记忆可遗传**：多候选竞争同一份食物池（轮转去次序偏差）+ Mind 记忆可遗传（红队自检纠正"阈值=生存闸非梯度"）
- [x] **第九步 记忆进演化循环**：`HeritableOrganism`（基因组+脑子）+ `fitness_coupled`（完整 FEP 回路）+ 语义查询 `Memory::any`（红队自检修复 recall 最近邻缺陷）
- [x] **第十步 `aesthetics`**：审美——凹效用 + 风险厌恶，冲突特征下取平衡点（非"全要"）
- [x] **第十一步 `thought`**：思想·内部内容泛化——隐状态投影到 2 独立通道，协同变化 + 泛化（**七性齐**）
- [x] **第十二步 思想进因果链**：Mind 用预测效价做目标派生（前瞻，非只看当前）
- [x] **第十三步 开放式演化·新颖度搜索**：`NoveltyArchive` 按新颖性选择、维持多样性（非单参数优化）
- [x] **第十四步 审美集成进 Mind**：风险厌恶塑形探索下界（`aesthetics` 接进回路）
- [x] **第十五步 FEP 真生成模型**：`GenerativeModel` 参数化预测 + 预测误差 + delta 规则学习（真变分推理）
- [x] **第十六步 重放防护 nonce**：`CreditProof` 加 nonce + 账本追踪已用 nonce，重放拒绝
- [x] **第十七步 QD MAP-Elites**：按行为分格、每格保留最优（发散且有用，非纯新颖度）
- [x] **第十八步 生成模型进因果链（FEP 闭环）**：Mind 用学到的生成模型做前瞻 + 预测误差驱动学习
- [x] **第十九步 POET 环境-解配对**：环境与解协同演化（环境变难、解变强），开放式演化最高形态
- [x] **第二十步 f64 定点化**：账本金额改 i128 定点整数（千分位），守恒精确成立
- [x] **第二十一步 端到端集成测试**：完整活体（soma+mind+memory+aesthetics+generative）跑 200 tick FEP 回路
- [x] **第二十二步 部署边界规格 + git 固化**：`DEPLOYMENT-BOUNDARY.md` + 首次提交 `e31fd65`（`cargo test` **67/67 绿，0.92s**）

## 里程碑

**赛博智能生命体 Rust 从零重写已达成完整、可验证、版本化里程碑**——十一模块 + 七文档，67 测试全绿，
覆盖七性 + FEP 闭环 + 演化四形态 + 安全（签名/防重放/定点）+ 端到端活体。

## 待办（可选深化）

1. **真实进程边界**（私钥只在独立 verifier 进程——部署级隔离，见 `DEPLOYMENT-BOUNDARY.md`）。
2. 深化单一维度：FEP 完整变分推理、审美集成进探索、POET 更复杂环境。
