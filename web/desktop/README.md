# 赛博生命体观测站 · 桌面版（Rust）

## 跑
双击 `启动观测站.cmd`，或：

```
target\release\observatory.exe
```

## 它做了什么

1. **内置 HTTP 服务**（127.0.0.1 随机端口，根目录 = `web/`）
   —— 不用 `file://`，因为星云是 iframe 嵌的，`file://` 下父子被当跨源会被 WebView2 拦。
   支持 Range（206），所以 114 段 webm 能正常播、能拖。
2. **记忆总线**
   - `POST /api/memory` `{text, imp?, cat?}` → 追加一条记忆 → 重写 `shiguang/embed.html` → 星图长出一颗新星
   - `GET /api/memory/version` 轮询，变了就热重载星云 iframe
   - 记忆落盘在 `shiguang/live-memory.json`
3. **原生窗口** wry + tao，用系统 WebView2。

## 参数

```
--serve-only          只跑服务不开窗（调试）
--page=ds/index.html  指定入口
--root=D:\\...\\web     指定资产根目录
```

## 构建

```
cargo build --release
```
需要 WebView2 运行时（Win11 自带）。
