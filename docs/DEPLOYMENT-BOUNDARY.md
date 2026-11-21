# 部署边界 · 真实进程隔离（唯一未落地项）

> 定稿：2026-11-21。回答一个问题：**Rust 单进程已经保证到什么程度，还需要部署层补什么。**

---

## 1. 单进程已经保证的（Rust 语义层，很强）

本项目在**一个进程内**已做到的最强隔离，靠的是 Rust 的**模块私有 + 能力分离**，不是注释：

| 保证 | 机制 |
| --- | --- |
| organism 不能自批收入 | `FoodTap` 只有 `try_eat`/`balance`，**没有 `credit` 方法** |
| organism 不能伪造授信 | `Verifier::signing_key` 是 `verifier` 模块**私有字段**，其他模块（soma/mind/coupling）编译期无法访问 |
| organism 不能读账本内部 | `FoodLedger` 的 `supply`/`consumed`/`verifying_key`/`used_nonces` 均私有 |
| organism 不能重放 | `credit` 查 `used_nonces`，同一 nonce 拒绝 |
| 守恒精确 | 金额 i128 定点，`supply+consumed` 整数精确 |

**关键点**：organism（soma/coupling）在同一个 crate 里，但它拿到的只是 `FoodTap`（一个 `&mut FoodLedger` 的受限视图），
Rust 的 `private` 字段把私钥、公钥、账本内部全部挡住。这不是"注释说别用"，是**编译器强制**。

## 2. 单进程还没保证的（诚实声明）

单进程的隔离依赖 **Rust 内存安全**。下面这些超出 Rust 语义能力，是"真实进程边界"要补的：

1. **内存破坏 / unsafe 越界**：如果某处 `unsafe` 或依赖里的漏洞能读到 `signing_key` 的字节，进程内无法阻止。
2. **反射 / 调试器**：同进程内 attach 调试器可读私钥内存。
3. **崩溃边界**：verifier 崩溃会连累整个活体进程（无故障隔离）。
4. **权限最小化**：理想是 verifier 进程运行在独立 OS 用户，agent 进程连它的文件/内存都碰不到。

## 3. 部署架构（要把上面 4 条做实，需要这样）

```
┌─────────────────────────┐        ┌─────────────────────────────┐
│  agent 进程（organism）   │  IPC   │  verifier 进程（独立 OS 用户）│
│  soma/mind/coupling      │ ─────▶ │  私钥只在内存，不写盘不进env  │
│  只持：公钥 + FoodTap     │ ◀───── │  暴露最小 API：               │
│  （消费侧）              │ receipt│   sign_credit(amount,nonce)   │
└─────────────────────────┘        └─────────────────────────────┘
                    │                           │
                    ▼                           ▼
            账本（只读余额 + 消费）         账本（授信入账，只增不减）
```

- **agent 侧**：`FoodTap`（`try_eat`/`balance`），无 `credit`、无私钥、无公钥读写。
- **verifier 侧**：`Verifier`（`sign_credit`），私钥只在其进程内存，`FoodLedger::credit` 验签 + 查 nonce。
- **IPC 通道**：授信请求 → 签名 → receipt 回传；agent 只见 receipt，见不到私钥字节。

## 4. 结论

- Rust 单进程已把"agent 不得自批收入"从**流程约定**变成**编译器强制**（能力分离 + 模块私有 + 签名 + nonce + 定点）。
- 剩下的是**威胁模型升级**（防内存破坏/调试器/崩溃扩散/权限最小化），这需要独立进程 + OS 隔离，
  是**部署架构**问题，不是 Rust crate 语义能承载的。
- 本仓库的 `verifier`/`ledger`/`FoodTap` 已经把"进程内可承载的极限"做到了：即使未来拆进程，
  只需把 `sign_credit` 与 `credit` 放到不同进程、中间加 IPC，**类型与签名逻辑一行都不用改**。
