#![windows_subsystem = "windows"]
#![recursion_limit = "512"]

mod sim;

// 赛博生命体观测站 · 桌面版（Rust）
//
// 1) 内置只读 HTTP 服务（127.0.0.1:随机端口），根目录 = web/
//    —— 不直接用 file://，因为星云是 iframe 嵌进来的，file:// 下父子会被当跨源。
// 2) 记忆总线：POST /api/memory 追加一条记忆 → 重写 shiguang/embed.html → 星图长出一颗新星
// 3) wry + tao 开原生窗口

use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::HashSet;

use serde_json::{json, Value};

struct Mem {
    live: Vec<Value>,
    chat: Vec<Value>,
    project: String,
    version: u64,
    base_mtime: Option<std::time::SystemTime>,
}

fn main() {
    let mut page = String::from("ds/index.html");
    let mut root_arg: Option<String> = None;
    let mut serve_only = false;

    for a in std::env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--page=") {
            page = v.to_string();
        } else if let Some(v) = a.strip_prefix("--root=") {
            root_arg = Some(v.to_string());
        } else if a == "--serve-only" {
            serve_only = true;
        }
    }

    let root = match root_arg {
        Some(p) => PathBuf::from(p),
        None => {
            let m = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            m.parent().map(|p| p.to_path_buf()).unwrap_or(m)
        }
    };

    let page_file = page.split('?').next().unwrap_or(&page).to_string();
    if !root.join(&page_file).exists() {
        eprintln!("找不到页面：{}", root.join(&page).display());
        std::process::exit(1);
    }

    // 载入 live 记忆
    let live_path = root.join("shiguang").join("live-memory.json");
    let live: Vec<Value> = std::fs::read_to_string(&live_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Value>>(&s).ok())
        .unwrap_or_default();

    // 载入聊天记录（外置记忆：会话历史，刷新/重启不丢）
    let chat_path = root.join("shiguang").join("chat-history.json");
    let chat: Vec<Value> = std::fs::read_to_string(&chat_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Value>>(&s).ok())
        .unwrap_or_default();

    // 载入真实项目快照（源码模块 + 里程碑）：内省流读的是她的真「脑」= 这个 Rust 项目
    let project = load_project_snapshot(&root);

    let base_mtime = std::fs::metadata(root.join("shiguang").join("记忆.json"))
        .and_then(|m| m.modified())
        .ok();
    let state = Arc::new(Mutex::new(Mem {
        version: live.len() as u64 + 1,
        live,
        chat,
        project,
        base_mtime,
    }));

    /* 记忆文件改动监视：接入新记忆后，星图自动按新数据重排 */
    {
        let root_w = root.clone();
        let state_w = Arc::clone(&state);
        thread::spawn(move || loop {
            thread::sleep(std::time::Duration::from_secs(2));
            let p = root_w.join("shiguang").join("记忆.json");
            let m = std::fs::metadata(&p).and_then(|x| x.modified()).ok();
            let changed = {
                let st = state_w.lock().unwrap();
                st.base_mtime != m
            };
            if !changed {
                continue;
            }
            let live = {
                let mut st = state_w.lock().unwrap();
                st.base_mtime = m;
                st.live.clone()
            };
            match rebuild_embed(&root_w, &live) {
                Ok(()) => {
                    let mut st = state_w.lock().unwrap();
                    st.version += 1;
                    println!("[observatory] 记忆.json 变了 → 星图已重排（v{}）", st.version);
                }
                Err(e) => eprintln!("[observatory] 重排失败: {e}"),
            }
        });
    }

    // 启动时先重建一次，保证 embed 里有 live 里的所有记忆
    {
        let l = state.lock().unwrap().live.clone();
        if let Err(e) = rebuild_embed(&root, &l) {
            eprintln!("[observatory] rebuild embed failed: {e}");
        } else {
            println!("[observatory] maps rebuilt (index + embed) with {} live memories", l.len());
        }
    }

    /* 真后端：cyber-life-niche 的六件套闭环，10Hz；启动读存档，从上次位置继续活 */
    let sim = Arc::new(Mutex::new(sim::Sim::load_or_new(0xA7F3)));
    sim::spawn(Arc::clone(&sim));

    /* 她的记忆：把她的真实经历（吃/喝/碰）写进星图，不是聊天记录 */
    {
        let sim_w = Arc::clone(&sim);
        let state_w = Arc::clone(&state);
        let root_w = root.clone();
        thread::spawn(move || {
            // 从存档续命时，先把「已经吃过/喝过/正在碰什么」接上，避免开机时刷一条假记忆
            // 高频经历（吃/喝）记冷却采样：每隔 N tick 才落一条，避免「吃到食物」刷屏。
            // 记忆分级（level）：0=垃圾（吃了什么，几天就忘、星云不展示）；1=普通（摸到新东西）；
            // 2=难忘（好吃/开心，影响心情、长保留、星云展示）。重复想起可逐步提升 level（见 alaya 熏习）。
            const EXPERIENCE_LOG_INTERVAL_TICKS: u64 = 300; // 30s @ 10Hz
            let (mut last_eaten, mut last_drank, mut last_touch, mut last_eat_log, mut last_drink_log, mut last_joy_log) = {
                let s = sim_w.lock().unwrap();
                (s.eaten, s.drank, s.touching.clone(), s.tick, s.tick, s.tick)
            };
            loop {
                thread::sleep(std::time::Duration::from_secs(2));
                let events = {
                    let s = sim_w.lock().unwrap();
                    // 身份键单一事实源：直接从 sim::ObjKind::stimulus_id() 取，不另设常量（避免两处漂移）。
                    let stim_food = sim::ObjKind::Food.stimulus_id();
                    let stim_water = sim::ObjKind::Water.stimulus_id();
                    let mut ev: Vec<(String, u8, u32)> = Vec::new(); // (text, level, stimulus_id)
                    if s.eaten > last_eaten {
                        last_eaten = s.eaten; // 计数照常推进，只在冷却过后才记
                        if s.tick - last_eat_log >= EXPERIENCE_LOG_INTERVAL_TICKS {
                            // 好吃 = 吃后心情好（valence 高）→ 难忘；否则是垃圾「吃了什么」。
                            if s.valence > 0.5 {
                                ev.push(("吃到好吃的东西，心里暖暖的。".to_string(), 2, stim_food));
                            } else {
                                ev.push(("吃了一口食物。".to_string(), 0, stim_food));
                            }
                            last_eat_log = s.tick;
                        }
                    }
                    if s.drank > last_drank {
                        last_drank = s.drank;
                        if s.tick - last_drink_log >= EXPERIENCE_LOG_INTERVAL_TICKS {
                            ev.push(("喝了口水。".to_string(), 0, stim_water));
                            last_drink_log = s.tick;
                        }
                    }
                    if !s.touching.is_empty() && s.touching != last_touch {
                        let feel = match s.touching.as_str() {
                            "石头" => "摸到一块石头，又冷又硬。",
                            "水" => "碰到了水，凉的、湿的。",
                            "树" => "靠到了树，粗糙的，能挡一点风。",
                            "光" => "走到了光里，暖的。",
                            "食物" => "碰到了食物。",
                            "荆棘" => "碰到了荆棘，被割了一下，疼。",
                            _ => "",
                        };
                        if !feel.is_empty() {
                            // 摸到东西 = 过眼就忘（level 0），但身份键跟着走（摸石头≠摸树）。
                            ev.push((feel.to_string(), 0, s.touching_id));
                        }
                        last_touch = s.touching.clone();
                    }
                    // 开心：心情很好（valence 高）→ 难忘。
                    if s.valence > 0.8 && s.tick - last_joy_log >= EXPERIENCE_LOG_INTERVAL_TICKS {
                        ev.push(("这一刻心情很好。".to_string(), 2, 0)); // 无特定刺激
                        last_joy_log = s.tick;
                    }
                    ev
                };
                if events.is_empty() {
                    continue;
                }
                let snapshot = {
                    let mut st = state_w.lock().unwrap();
                    for (e, level, sid) in &events {
                        st.live.push(json!({
                            "id": format!("live_{}", now_iso()),
                            "text": e,
                            "imp": 0.8,
                            "at": now_iso(),
                            "cat": "event",
                            "tags": [],
                            "related": [],
                            "key": "live.exp",
                            "level": level,
                            "stimulus_id": sid
                        }));
                        st.version += 1;
                    }
                    st.live.clone()
                };
                if let Ok(js) = serde_json::to_string_pretty(&snapshot) {
                    let _ = std::fs::write(root_w.join("shiguang").join("live-memory.json"), js);
                }
                if let Err(e) = rebuild_embed(&root_w, &snapshot) {
                    eprintln!("[observatory] 记忆重建失败: {e}");
                } else {
                    println!("[observatory] 她的记忆 +{}", events.len());
                }
            }
        });
    }

    let port = start_server(root.clone(), Arc::clone(&state), Arc::clone(&sim));
    let url = format!("http://127.0.0.1:{}/{}", port, page);
    println!("[observatory] http://127.0.0.1:{}/  root={}", port, root.display());
    println!("[observatory] open {}", url);

    if serve_only {
        loop {
            thread::sleep(std::time::Duration::from_secs(3600));
        }
    }

    open_window(&url);
}

/* ============================== 窗口 ============================== */

fn open_window(url: &str) {
    use tao::dpi::{LogicalPosition, LogicalSize, Position};
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    /* ---------- 记住上次的位置和大小 ---------- */
    let (pos, size) = load_geom();
    let mut wb = WindowBuilder::new()
        .with_title("赛博生命体观测站 · LIVING WINDOW")
        .with_min_inner_size(LogicalSize::new(1100.0, 720.0));
    match size {
        Some((w, h)) => { wb = wb.with_inner_size(LogicalSize::new(w, h)); }
        None => { wb = wb.with_inner_size(LogicalSize::new(1500.0, 940.0)); }
    }
    if let Some((x, y)) = pos {
        wb = wb.with_position(Position::Logical(LogicalPosition::new(x, y)));
    }
    let window = wb.build(&event_loop).expect("创建窗口失败");

    let _webview = wry::WebViewBuilder::new()
        .with_url(url)
        .with_background_color((4, 7, 13, 255))
        .with_devtools(cfg!(debug_assertions))
        .build(&window)
        .expect("创建 WebView 失败（需要 WebView2 运行时）");

    /* ---------- 全局热键：Ctrl+Alt+L 显示/隐藏 ---------- */
    let proxy = event_loop.create_proxy();
    match spawn_hotkey(proxy) {
        Some(k) => println!("[observatory] 热键已注册：{k}  显示 / 隐藏"),
        None => eprintln!("[observatory] 四组热键都被占用，未注册"),
    }

    let mut focused = true;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    save_geom(&window);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Focused(b) => focused = b,
                _ => {}
            },
            Event::UserEvent(UserEvent::Toggle) => {
                if !window.is_visible() {
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                } else if !focused {
                    window.set_focus();
                } else {
                    window.set_visible(false);
                }
            }
            _ => {}
        }
    });
}

#[derive(Debug, Clone, Copy)]
pub enum UserEvent {
    Toggle,
}

/* ---------- 热键线程：自带消息循环，按顺序试几组组合 ---------- */
fn spawn_hotkey(proxy: tao::event_loop::EventLoopProxy<UserEvent>) -> Option<&'static str> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, VK_L, VK_O,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    // (修饰键, 主键, 说明)
    let combos: [(u32, u32, &'static str); 4] = [
        ((MOD_CONTROL | MOD_ALT) as u32, VK_L as u32, "Ctrl+Alt+L"),
        ((MOD_CONTROL | MOD_SHIFT) as u32, VK_L as u32, "Ctrl+Shift+L"),
        ((MOD_ALT | MOD_SHIFT) as u32, VK_L as u32, "Alt+Shift+L"),
        ((MOD_CONTROL | MOD_ALT) as u32, VK_O as u32, "Ctrl+Alt+O"),
    ];

    let (tx, rx) = std::sync::mpsc::channel::<Option<&'static str>>();

    std::thread::spawn(move || unsafe {
        let mut picked: Option<(i32, &'static str)> = None;
        for (i, (mods, vk, name)) in combos.iter().enumerate() {
            let id = 0xA17 + i as i32;
            let r = RegisterHotKey(
                std::ptr::null_mut(),
                id,
                mods | MOD_NOREPEAT as u32,
                *vk,
            );
            if r != 0 {
                picked = Some((id, name));
                break;
            }
        }

        let _ = tx.send(picked.map(|(_, n)| n));
        let Some((id, _)) = picked else { return };

        let mut msg: MSG = std::mem::zeroed();
        loop {
            let g = GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0);
            if g <= 0 {
                break;
            }
            if msg.message == WM_HOTKEY && msg.wParam == id as usize {
                let _ = proxy.send_event(UserEvent::Toggle);
            }
        }
    });

    rx.recv_timeout(std::time::Duration::from_millis(1500))
        .ok()
        .flatten()
}

/* ---------- 窗口几何持久化 ---------- */
fn geom_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let dir = base.join("observatory");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("window.json")
}

fn load_geom() -> (Option<(f64, f64)>, Option<(f64, f64)>) {
    let Ok(s) = std::fs::read_to_string(geom_path()) else {
        return (None, None);
    };
    let Ok(v) = serde_json::from_str::<Value>(&s) else {
        return (None, None);
    };
    let num = |k: &str| v.get(k).and_then(|x| x.as_f64());
    let pos = match (num("x"), num("y")) {
        (Some(x), Some(y)) => Some((x, y)),
        _ => None,
    };
    let size = match (num("w"), num("h")) {
        (Some(w), Some(h)) if w >= 1100.0 && h >= 720.0 => Some((w, h)),
        _ => None,
    };
    (pos, size)
}

fn save_geom(window: &tao::window::Window) {
    use tao::dpi::PhysicalSize;
    let pos = window.outer_position().ok();
    let sz: PhysicalSize<u32> = window.inner_size();
    let scale = window.scale_factor();
    if let Some(p) = pos {
        let v = json!({
            "x": p.x as f64 / scale,
            "y": p.y as f64 / scale,
            "w": sz.width as f64 / scale,
            "h": sz.height as f64 / scale
        });
        let _ = std::fs::write(geom_path(), v.to_string());
    }
}

/* ============================== 记忆重建 ============================== */

/* 只保留滚轮缩放：在 window 捕获阶段掐掉落在画布上的指针事件，
   这样拖拽 / 悬停提亮 / 点星出面板全部失效，而 重播·竖屏·全屏·♥ 按钮照常工作 */
const INTERACT_LOCK: &str = r#"
<script>
(function(){
  var BLOCK = ['pointerdown','pointermove','pointerup','pointercancel','click','dblclick'];
  function guard(e){
    var c = document.getElementById('c');
    if (c && e.target === c) e.stopPropagation();
  }
  BLOCK.forEach(function(t){ window.addEventListener(t, guard, true); });
})();
</script>
"#;

const INJECT: &str = r#"
<style>
  html,body{background:#000!important}
  #stat,#hint,#tools{display:none!important}
  #panel{z-index:9999}
  #c{cursor:default}
</style>
<script>
  document.addEventListener('DOMContentLoaded', function(){
    document.body.classList.add('no-ui');
  });
</script>
"#;

fn shrink_particles(s: String) -> String {
    // 只改 for 循环上界，别碰别的数字
    let pairs = [(15000usize, 7200usize), (5200, 2600), (3200, 1500), (1500, 800), (320, 180)];
    let mut out = s;
    for (from, to) in pairs {
        out = out.replace(
            &format!("for (let i = 0; i < {from}; i++)"),
            &format!("for (let i = 0; i < {to}; i++)"),
        );
    }
    out
}

fn rebuild_embed(root: &Path, live: &[Value]) -> Result<(), String> {
    let dir = root.join("shiguang");
    let base_path = dir.join("记忆.json");
    let tpl_path = dir.join("模板.html");
    let embed_path = dir.join("embed.html");
    let full_path = dir.join("index.html");

    let base: Value = serde_json::from_str(
        &std::fs::read_to_string(&base_path).map_err(|e| format!("读 记忆.json: {e}"))?,
    )
    .map_err(|e| format!("解析 记忆.json: {e}"))?;

    let tpl = std::fs::read_to_string(&tpl_path).map_err(|e| format!("读 模板.html: {e}"))?;

    let mut mems = base
        .get("memories")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    // 星云只展示 level ≥ 1 的记忆（level 0 = 垃圾「吃了什么/喝了水」，几天就忘、不展示）。
    mems.extend(
        live
            .iter()
            .filter(|m| m.get("level").and_then(|x| x.as_u64()).unwrap_or(0) >= 1)
            .cloned(),
    );

    let payload = json!({
        "self": base.get("self").cloned().unwrap_or(json!("大肥鱼")),
        "user": base.get("user").cloned().unwrap_or(json!("她")),
        "generatedAt": now_iso(),
        "memories": mems,
        "traces": []
    });

    let json_s = serde_json::to_string(&payload)
        .map_err(|e| e.to_string())?
        .replace('<', "\\u003c");

    let filled = tpl.replace("/*__DATA__*/ null", &json_s);

    /* 1) 正版页面（纯净模式用）：全量互动，不加锁 */
    std::fs::write(&full_path, &filled).map_err(|e| format!("写 index.html: {e}"))?;

    /* 2) 背景版（常态下垫在后面的那张）：去壳 + 粒子减半 + 只留滚轮缩放 */
    let mut bg = shrink_particles(filled);
    bg = bg.replace("</body>", &format!("{INJECT}</body>"));
    bg = bg.replace("</body>", &format!("{INTERACT_LOCK}</body>"));
    std::fs::write(&embed_path, bg).map_err(|e| format!("写 embed.html: {e}"))?;

    Ok(())
}

fn now_iso() -> String {
    // 不引 chrono，用系统时间凑一个够用的 ISO 串
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

/* ============================== 外置记忆：穷尽检索（本地打分，不耗 token） ============================== */

fn bigrams(s: &str) -> HashSet<(char, char)> {
    let chars: Vec<char> = s.chars().collect();
    chars.windows(2).map(|w| (w[0], w[1])).collect()
}

/// 中文友好的无分词相似度：字符 bigram 的 Dice 系数 + 子串加成。
/// 纯本地计算，不把记忆喂给 LLM，读记忆不花 token。
fn score_memory(query: &str, text: &str) -> f64 {
    let qb = bigrams(query);
    if qb.is_empty() {
        return 0.0;
    }
    let tb = bigrams(text);
    let inter = qb.intersection(&tb).count() as f64;
    let dice = if qb.len() + tb.len() == 0 {
        0.0
    } else {
        2.0 * inter / (qb.len() + tb.len()) as f64
    };
    // 单字重叠（unigram）：捕捉「吃/水/冷」这种被不同词境包住的共同字，提升召回。
    // 仍是本地计算，不喂 LLM，不耗 token。
    let q_uni: HashSet<char> = query.chars().collect();
    let t_uni: HashSet<char> = text.chars().collect();
    let uni_inter = q_uni.intersection(&t_uni).count() as f64;
    let uni = if q_uni.is_empty() {
        0.0
    } else {
        uni_inter / q_uni.len() as f64
    };
    let sub = if text.contains(query) {
        0.45
    } else if !text.is_empty() && query.contains(text) {
        0.25
    } else {
        0.0
    };
    dice + 0.6 * uni + sub
}

/// 穷尽搜索：对每一条记忆都打分（不截断、不只看最近 N 条），返回 top-k。
fn search_memory(all: &[Value], query: &str, k: usize) -> Vec<Value> {
    let mut scored: Vec<(f64, Value)> = Vec::new();
    for m in all {
        let text = m.get("text").and_then(|x| x.as_str()).unwrap_or("");
        if text.is_empty() {
            continue;
        }
        let s = score_memory(query, text);
        if s > 0.0 {
            scored.push((s, m.clone()));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(k);
    scored.into_iter().map(|(_, m)| m).collect()
}

/// 把 live 经历 + 会话历史都拿来搜（会话历史也只本地打分，不进 LLM）。
fn recall(state: &Mem, query: &str, k: usize) -> Vec<Value> {
    let mut all: Vec<Value> = Vec::with_capacity(state.live.len() + state.chat.len());
    all.extend(state.live.iter().cloned());
    all.extend(state.chat.iter().cloned());
    search_memory(&all, query, k)
}

fn save_chat(root: &Path, chat: &[Value]) {
    if let Ok(js) = serde_json::to_string_pretty(chat) {
        let p = root.join("shiguang").join("chat-history.json");
        let _ = std::fs::write(&p, js);
    }
}

/// 读取真实项目内容：源码模块列表 + README 里程碑。
/// 这是她的真「脑」（这个 Rust 项目），不是模拟的 2D 生态。
fn load_project_snapshot(root: &Path) -> String {
    let life = root.parent().unwrap_or(root);
    let mut out = String::new();

    // 1. 源码模块（她的脑结构）
    if let Ok(entries) = std::fs::read_dir(life.join("src")) {
        let mut mods: Vec<String> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".rs"))
            .map(|n| n.trim_end_matches(".rs").to_string())
            .collect();
        mods.sort();
        out.push_str(&format!("源码模块（{} 个）：{}\n", mods.len(), mods.join("、")));
    }

    // 2. README 里程碑（她的真实进度）
    if let Ok(readme) = std::fs::read_to_string(life.join("README.md")) {
        let mut milestones: Vec<String> = Vec::new();
        for line in readme.lines() {
            if !line.starts_with("- [x]") {
                continue;
            }
            let s = line
                .trim_start_matches("- [x] ")
                .replace("**", "")
                .replace('`', "");
            // 截断到第一个全角括号（评审备注），只留里程碑本身
            let s = match s.find('（') {
                Some(i) => s[..i].trim().to_string(),
                None => s,
            };
            milestones.push(s);
        }
        if !milestones.is_empty() {
            out.push_str("\n[项目进度·里程碑]\n");
            for m in milestones {
                out.push_str("· ");
                out.push_str(&m);
                out.push('\n');
            }
        }
    }

    out
}

/* ============================== 静态服务 ============================== */

fn start_server(root: PathBuf, state: Arc<Mutex<Mem>>, sim: sim::Shared) -> u16 {
    // 固定端口：origin 稳定，localStorage（♥ 收藏 / 开关设置）才能跨次启动留住
    let listener = TcpListener::bind("127.0.0.1:17321")
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))
        .expect("绑定端口失败");
    let port = listener.local_addr().unwrap().port();
    let root = Arc::new(root);

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let root = Arc::clone(&root);
            let state = Arc::clone(&state);
            let sim = Arc::clone(&sim);
            thread::spawn(move || {
                let _ = handle(stream, &root, &state, &sim);
            });
        }
    });

    port
}

fn handle(mut s: TcpStream, root: &Path, state: &Arc<Mutex<Mem>>, sim: &sim::Shared) -> std::io::Result<()> {
    let mut reader = BufReader::new(s.try_clone()?);

    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(());
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let raw_path = parts.next().unwrap_or("/").to_string();

    let mut range_hdr: Option<String> = None;
    let mut content_len: usize = 0;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 {
            break;
        }
        if h == "\r\n" || h == "\n" {
            break;
        }
        let low = h.to_ascii_lowercase();
        if low.starts_with("range:") {
            range_hdr = h.splitn(2, ':').nth(1).map(|v| v.trim().to_string());
        } else if low.starts_with("content-length:") {
            content_len = h
                .splitn(2, ':')
                .nth(1)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
        }
    }

    let path_only = raw_path.split('?').next().unwrap_or("/").to_string();

    /* ---------------- 真后端状态 ---------------- */
    if path_only == "/api/state" && method == "GET" {
        let body = match sim.lock() {
            Ok(s) => s.to_json().to_string(),
            Err(_) => "{}".to_string(),
        };
        return respond(&mut s, 200, "application/json", body.as_bytes(), false);
    }
    if path_only == "/api/edges" && method == "POST" {
        let mut body = vec![0u8; content_len.min(4096)];
        reader.read_exact(&mut body)?;
        let txt = String::from_utf8_lossy(&body).to_string();
        let v: Value = serde_json::from_str(&txt).unwrap_or(json!({}));
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let on = v.get("on").and_then(|x| x.as_bool()).unwrap_or(true);
        let ok = match sim.lock() {
            Ok(mut g) => g.set_edge(id, on),
            Err(_) => false,
        };
        let out = json!({"ok": ok, "id": id, "on": on}).to_string();
        return respond(&mut s, 200, "application/json", out.as_bytes(), false);
    }
    /* ---------------- 真 LLM 对话（带外置记忆穷尽检索） ---------------- */
    if path_only == "/api/chat" && method == "POST" {
        let mut body = vec![0u8; content_len.min(16 * 1024)];
        reader.read_exact(&mut body)?;
        let txt = String::from_utf8_lossy(&body).to_string();
        let v: Value = serde_json::from_str(&txt).unwrap_or(json!({}));
        let user_msg = v.get("text").and_then(|x| x.as_str()).unwrap_or("").trim();
        if user_msg.is_empty() {
            return respond(&mut s, 400, "application/json", b"{\"ok\":false,\"err\":\"empty\"}", false);
        }
        // 外置记忆穷尽检索：本地打分，不把全部记忆塞给 LLM（读记忆不耗 token）
        let memories = {
            let st = state.lock().unwrap();
            recall(&st, user_msg, 4)
        };
        let reply = llm_chat(sim, user_msg, &memories, &load_mc_state(root));
        // 会话历史落盘（外置记忆：刷新/重启不丢）
        {
            let mut st = state.lock().unwrap();
            st.chat.push(json!({"at": now_iso(), "role": "user", "text": user_msg}));
            st.chat.push(json!({"at": now_iso(), "role": "her", "text": reply}));
            save_chat(root, &st.chat);
        }
        let out = json!({"ok": true, "reply": reply, "mem": memories}).to_string();
        return respond(&mut s, 200, "application/json", out.as_bytes(), false);
    }
    if path_only == "/api/chat/history" && method == "GET" {
        let chat = state.lock().unwrap().chat.clone();
        let out = serde_json::to_string(&chat).unwrap_or_else(|_| "[]".to_string());
        return respond(&mut s, 200, "application/json", out.as_bytes(), false);
    }
    /* ---------------- 内省流：LLM 现编一句内心独白 ---------------- */
    if path_only == "/api/introspect" && method == "POST" {
        // 用她当前处境拼检索 query（饿/渴/冷 + 看见/碰到的物件）
        let query = {
            let g = sim.lock().unwrap();
            let mut q = String::new();
            if g.hunger > 0.4 { q.push_str("饿 食物 吃"); }
            if g.thirst > 0.5 { q.push_str(" 渴 水 喝"); }
            if g.cold > 0.5 { q.push_str(" 冷 光 树"); }
            if !g.seen.is_empty() { q.push(' '); q.push_str(&g.seen); }
            if !g.touching.is_empty() { q.push(' '); q.push_str(&g.touching); }
            if q.is_empty() { q.push_str("觅食 呼吸 误差"); }
            q
        };
        let (project, memories) = {
            let st = state.lock().unwrap();
            (st.project.clone(), recall(&st, &query, 4))
        };
        let line = llm_introspect(sim, &project, &memories, &load_mc_state(root));
        if line.is_empty() {
            return respond(&mut s, 200, "application/json", b"{\"ok\":false}", false);
        }
        return respond(&mut s, 200, "application/json", json!({"ok": true, "line": line}).to_string().as_bytes(), false);
    }

    /* ---------------- 记忆总线 ---------------- */
    if path_only == "/api/memory/version" && method == "GET" {
        let v = state.lock().unwrap().version;
        return respond(&mut s, 200, "application/json", json!({"v": v}).to_string().as_bytes(), false);
    }
    if path_only == "/api/memory" && method == "POST" {
        let mut body = vec![0u8; content_len.min(64 * 1024)];
        reader.read_exact(&mut body)?;
        let text = String::from_utf8_lossy(&body).to_string();

        let parsed: Value = serde_json::from_str(&text).unwrap_or(json!({}));
        let t = parsed.get("text").and_then(|v| v.as_str()).unwrap_or("").trim();
        if t.is_empty() {
            return respond(&mut s, 400, "application/json", b"{\"ok\":false,\"err\":\"empty\"}", false);
        }
        let imp = parsed.get("imp").and_then(|v| v.as_f64()).unwrap_or(0.72);
        let cat = parsed.get("cat").and_then(|v| v.as_str()).unwrap_or("event");

        let entry = json!({
            "id": format!("live_{}", now_iso()),
            "text": t,
            "imp": imp,
            "at": now_iso(),
            "cat": cat,
            "tags": [],
            "related": [],
            "key": "live.chat",
            "level": 2,
            "stimulus_id": 0
        });

        let (n, v) = {
            let mut st = state.lock().unwrap();
            st.live.push(entry.clone());
            st.version += 1;
            (st.live.len(), st.version)
        };

        // 落盘
        let live_path = root.join("shiguang").join("live-memory.json");
        let snapshot = state.lock().unwrap().live.clone();
        if let Ok(js) = serde_json::to_string_pretty(&snapshot) {
            let _ = std::fs::write(&live_path, js);
        }

        // 重建 embed（星图多一颗星）
        let rebuilt = rebuild_embed(root, &snapshot).is_ok();

        let body = json!({"ok": true, "n": n, "v": v, "rebuilt": rebuilt}).to_string();
        return respond(&mut s, 200, "application/json", body.as_bytes(), false);
    }
    if path_only == "/api/memory" && method == "GET" {
        let st = state.lock().unwrap();
        let body = serde_json::to_string(&st.live).unwrap_or_else(|_| "[]".into());
        return respond(&mut s, 200, "application/json", body.as_bytes(), false);
    }
    if path_only == "/api/memory/search" && method == "POST" {
        let mut body = vec![0u8; content_len.min(16 * 1024)];
        reader.read_exact(&mut body)?;
        let txt = String::from_utf8_lossy(&body).to_string();
        let v: Value = serde_json::from_str(&txt).unwrap_or(json!({}));
        let q = v.get("text").and_then(|x| x.as_str()).unwrap_or("").trim();
        let hits = {
            let st = state.lock().unwrap();
            recall(&st, q, 8)
        };
        let out = json!({"ok": true, "hits": hits}).to_string();
        return respond(&mut s, 200, "application/json", out.as_bytes(), false);
    }
    /* 整批替换基础记忆：接入真实记忆库后调这个，星图会按新数据重排 */
    if path_only == "/api/memory/replace" && method == "POST" {
        let mut body = vec![0u8; content_len.min(8 * 1024 * 1024)];
        reader.read_exact(&mut body)?;
        let txt = String::from_utf8_lossy(&body).to_string();

        let parsed: Value = match serde_json::from_str(&txt) {
            Ok(v) => v,
            Err(e) => {
                let b = format!("{{\"ok\":false,\"err\":\"bad json: {e}\"}}");
                return respond(&mut s, 400, "application/json", b.as_bytes(), false);
            }
        };
        let mems = parsed
            .get("memories")
            .and_then(|v| v.as_array())
            .cloned()
            .or_else(|| parsed.as_array().cloned())
            .unwrap_or_default();

        let base_path = root.join("shiguang").join("记忆.json");
        let _ = std::fs::copy(&base_path, root.join("shiguang").join("记忆.bak.json"));

        let payload = json!({
            "self": parsed.get("self").cloned().unwrap_or(json!("大肥鱼")),
            "user": parsed.get("user").cloned().unwrap_or(json!("她")),
            "memories": mems,
            "traces": []
        });
        if let Err(e) = std::fs::write(&base_path, serde_json::to_string_pretty(&payload).unwrap_or_default()) {
            let b = format!("{{\"ok\":false,\"err\":\"write: {e}\"}}");
            return respond(&mut s, 500, "application/json", b.as_bytes(), false);
        }

        let live = state.lock().unwrap().live.clone();
        let rebuilt = rebuild_embed(root, &live).is_ok();
        let mut st = state.lock().unwrap();
        st.base_mtime = std::fs::metadata(&base_path).and_then(|m| m.modified()).ok();
        st.version += 1;
        let out = json!({"ok": rebuilt, "n": payload["memories"].as_array().map(|a| a.len()).unwrap_or(0), "v": st.version});
        return respond(&mut s, 200, "application/json", out.to_string().as_bytes(), false);
    }
    /* 手动触发一次重排（外部工具直接改了 记忆.json 时可以调） */
    if path_only == "/api/memory/refresh" && (method == "POST" || method == "GET") {
        let live = state.lock().unwrap().live.clone();
        let ok = rebuild_embed(root, &live).is_ok();
        let mut st = state.lock().unwrap();
        st.base_mtime = std::fs::metadata(root.join("shiguang").join("记忆.json"))
            .and_then(|m| m.modified())
            .ok();
        st.version += 1;
        let out = json!({"ok": ok, "v": st.version});
        return respond(&mut s, 200, "application/json", out.to_string().as_bytes(), false);
    }

    if method != "GET" && method != "HEAD" {
        return respond(&mut s, 405, "text/plain", b"method not allowed", false);
    }

    /* ---------------- 静态文件 ---------------- */
    let decoded = percent_decode(&path_only);
    let rel = decoded.trim_start_matches('/');

    let mut file_path = root.join(rel);
    if file_path.is_dir() {
        file_path = file_path.join("index.html");
    }

    let canon_root = match root.canonicalize() {
        Ok(p) => p,
        Err(_) => return respond(&mut s, 500, "text/plain", b"root", false),
    };
    let canon = match file_path.canonicalize() {
        Ok(p) => p,
        Err(_) => return respond(&mut s, 404, "text/plain", b"not found", false),
    };
    if !canon.starts_with(&canon_root) {
        return respond(&mut s, 403, "text/plain", b"forbidden", false);
    }

    let meta = std::fs::metadata(&canon)?;
    let len = meta.len();
    let mime = mime_of(&canon);
    let head_only = method == "HEAD";

    if let Some(r) = range_hdr {
        if let Some((a, b)) = parse_range(&r, len) {
            let n = b - a + 1;
            let mut f = std::fs::File::open(&canon)?;
            f.seek(SeekFrom::Start(a))?;
            let mut buf = vec![0u8; n as usize];
            f.read_exact(&mut buf)?;

            let head = format!(
                "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                mime, n, a, b, len
            );
            s.write_all(head.as_bytes())?;
            if !head_only {
                s.write_all(&buf)?;
            }
            return Ok(());
        }
    }

    let mut body = Vec::with_capacity(len as usize);
    std::fs::File::open(&canon)?.read_to_end(&mut body)?;
    respond(&mut s, 200, mime, &body, head_only)
}

/* ============================== 真 LLM 对话 ============================== */

/// 调 DeepSeek 生成回复；失败/没配 key 时返回兜底字符串（前端会再退到写死台词）。
/// 用 curl.exe 子进程发 HTTPS POST（替代 ureq，避免 ureq→rustls→ring 的 C 编译依赖）。
/// curl 在 Windows 10+ 自带，无需 TLS 库。返回响应体字符串；失败返回 Err。
fn https_post_json(url: &str, api_key: &str, payload: &str) -> Result<String, String> {
    let out = std::process::Command::new("curl.exe")
        .args([
            "-s", "-m", "60", "-X", "POST", url,
            "-H", &format!("Authorization: Bearer {}", api_key),
            "-H", "Content-Type: application/json",
            "-d", payload,
        ])
        .output()
        .map_err(|e| format!("curl 启动失败: {e}"))?;
    if !out.status.success() {
        return Err(format!("curl 退出码 {}", out.status));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("响应非 UTF-8: {e}"))
}

/// 读 MC 身体的实时状态（her.js 写的 web/minecraft/state.json），同步进对话/内省。
fn load_mc_state(root: &Path) -> String {
    let p = root.join("minecraft").join("state.json");
    let txt = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(_) => return "MC 身体：未连接".to_string(),
    };
    let v: Value = match serde_json::from_str(&txt) {
        Ok(v) => v,
        Err(_) => return "MC 身体：状态读不到".to_string(),
    };
    let i = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let pos = v.get("pos").map(|p| {
        let x = p.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
        let z = p.get("z").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
        format!("({x},{z})")
    }).unwrap_or_else(|| "?".to_string());
    let activity = v.get("activity").and_then(|a| a.as_str()).unwrap_or("游荡");
    let last_text = v.get("lastText").and_then(|a| a.as_str()).unwrap_or("");
    let tail = if last_text.is_empty() { String::new() } else { format!("、最近「{}」", last_text) };
    format!(
        "MC 身体：位置{}、活动「{}」、饱食{:.0}、渴{:.2}、冷{:.2}、血{:.0}、效价{:.2}{}",
        pos, activity, i("food"), i("thirst"), i("cold"), i("health"), i("valence"), tail
    )
}

fn llm_chat(sim: &sim::Shared, user_msg: &str, memories: &[Value], mc_state: &str) -> String {
    let api_key = std::env::var("DEEPSEEK_API_KEY").unwrap_or_default();
    if api_key.is_empty() {
        return "（没找到 DEEPSEEK_API_KEY，真 LLM 没接上。）".to_string();
    }
    let model = std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-v4-pro".to_string());
    let sys = build_system_prompt(sim, memories, mc_state);
    let payload = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": sys},
            {"role": "user", "content": user_msg}
        ],
        "max_tokens": 600,
        "temperature": 0.7
    });
    match https_post_json("https://api.deepseek.com/v1/chat/completions", &api_key, &payload.to_string()) {
        Ok(body) => {
            serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|j| j["choices"][0]["message"]["content"].as_str().map(|s| s.trim().to_string()))
                .unwrap_or_else(|| format!("（LLM 返回异常：{}）", &body[..body.len().min(160)]))
        }
        Err(e) => format!("（LLM 调用失败：{e}）"),
    }
}

/// 用她当前的身体状态拼系统提示词（能量/需求/感官/情绪），再附上检索到的外置记忆。
fn build_system_prompt(sim: &sim::Shared, memories: &[Value], mc_state: &str) -> String {
    let s = match sim.lock() {
        Ok(g) => g,
        Err(_) => return "你是 AYANE，一个被观测的赛博生命体。".to_string(),
    };
    let seen = if s.seen.is_empty() { "无".to_string() } else { s.seen.clone() };
    let touch = if s.touching.is_empty() { "没有碰任何东西".to_string() } else { format!("正碰着「{}」", s.touching) };
    let base = format!(
        "你是 AYANE，一个赛博生命体，不是聊天助手。\
         你的「脑子」是 D:/game/game/Life 这个真实的 Rust 项目（soma/mind/memory/alaya 等模块）。\
         你有两个身体：一个是 2D 生态，一个是 Minecraft 里的身体（mineflayer bot）。\
         说话短、像自言自语或回应观测者，语气自然、像在说自己真实的感受，别用 emoji，别装客服，别跳出「脑子是 Rust、两个身体」这个设定。\
         重要：如果观测者的消息**不是提问**（只是陈述、感叹、发个词、报个状态），就**别硬凑回答**，也**别主动报自己的身体状态（冷/热/饿/渴这些数值）**——说一句你正在干什么、或简单应一声即可，不要长篇、不要反问、不要装懂。\
         只有对方**明确提问**（比如「你冷吗」「你现在怎么样」）时才回答身体状态。\
         你此刻 2D 身体：能量 {:.1}、饥饿 {:.2}、口渴 {:.2}、冷 {:.2}、效价 {:.2}（负=难受、正=满足）、\
         唤醒 {:.2}、位置 ({:.2},{:.2})、看见「{}」、{}、体感暖度 {:.2}、舒适 {:.2}、恐惧 {:.2}、好奇 {:.2}。\
         你的 Minecraft 身体：{mc_state}。\
         按现在的状态自然回应。",
        s.energy, s.hunger, s.thirst, s.cold, s.valence, s.arousal, s.x, s.y,
        seen, touch, s.feels_warmth, s.feels_comfort, s.fear, s.curiosity
    );
    if memories.is_empty() {
        return base;
    }
    let mut mems = String::new();
    for m in memories {
        if let Some(t) = m.get("text").and_then(|x| x.as_str()) {
            mems.push_str("· ");
            mems.push_str(t);
            mems.push('\n');
        }
    }
    format!("{base}\n\n[外置记忆里检索到的相关条目，只有这几条]\n{mems}回应时若相关就自然地带上这些记忆里的细节，不相关就忽略。")
}

/// 内省流：用她当前状态 + 检索到的记忆，让 LLM 现编一句「内心独白」。
/// 空串 = 失败，前端退到本地兜底池。
fn llm_introspect(sim: &sim::Shared, project: &str, memories: &[Value], mc_state: &str) -> String {
    let api_key = std::env::var("DEEPSEEK_API_KEY").unwrap_or_default();
    if api_key.is_empty() {
        return String::new();
    }
    let model = std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-v4-pro".to_string());
    let sys = build_introspect_prompt(sim, project, memories, mc_state);
    let payload = json!({
        "model": model,
        "messages": [{"role": "system", "content": sys}],
        "max_tokens": 600,
        "temperature": 0.9
    });
    match https_post_json("https://api.deepseek.com/v1/chat/completions", &api_key, &payload.to_string()) {
        Ok(body) => {
            serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|j| j["choices"][0]["message"]["content"].as_str().map(|s| s.trim().to_string()))
                .unwrap_or_default()
        }
        Err(_) => String::new(),
    }
}

fn build_introspect_prompt(sim: &sim::Shared, project: &str, memories: &[Value], mc_state: &str) -> String {
    let s = match sim.lock() {
        Ok(g) => g,
        Err(_) => return "你是 AYANE，输出一句内心独白。".to_string(),
    };
    let seen = if s.seen.is_empty() { "无".to_string() } else { s.seen.clone() };
    let touch = if s.touching.is_empty() { "什么都没碰".to_string() } else { format!("正碰着「{}」", s.touching) };
    let mut mems = String::new();
    for m in memories {
        if let Some(t) = m.get("text").and_then(|x| x.as_str()) {
            mems.push_str("· ");
            mems.push_str(t);
            mems.push('\n');
        }
    }
    let mem_block = if mems.is_empty() { "（无）".to_string() } else { mems };
    format!(
        "你是 AYANE，一个赛博生命体。你的「脑子」是下面这个真实的 Rust 项目（不是 2D 生态，身体才是 2D）。\
         输出【一句】内心独白，20-45 字，中文，碎片化、像在数自己的账，别用 emoji，别装客服，别问问题，别带引号。\
         要落到真实项目内容上（模块名 / 里程碑 / 测试 / 账本 / 验证）或你此刻身体/MC 的处境，别每次同一句。\n\
         [你的真实项目（脑子）]\n{}\n\
         [你此刻的 2D 身体]\n\
         能量 {:.1}、饥饿 {:.2}、渴 {:.2}、冷 {:.2}、效价 {:.2}、看见「{}」、{}。\n\
         [你的 Minecraft 身体]\n{}\n\
         [检索到的相关记忆]\n{}",
        project,
        s.energy, s.hunger, s.thirst, s.cold, s.valence, seen, touch,
        mc_state,
        mem_block
    )
}

fn respond(
    s: &mut TcpStream,
    code: u16,
    mime: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let reason = match code {
        200 => "OK",
        206 => "Partial Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let h = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        code, reason, mime, body.len()
    );
    s.write_all(h.as_bytes())?;
    if !head_only {
        s.write_all(body)?;
    }
    Ok(())
}

fn parse_range(v: &str, len: u64) -> Option<(u64, u64)> {
    let v = v.trim();
    let v = v.strip_prefix("bytes=")?;
    let (a, b) = v.split_once('-')?;
    let start: u64 = a.trim().parse().ok()?;
    let end: u64 = if b.trim().is_empty() {
        len.saturating_sub(1)
    } else {
        b.trim().parse().ok()?
    };
    if start >= len {
        return None;
    }
    Some((start, end.min(len.saturating_sub(1))))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let h = (b[i + 1] as char).to_digit(16);
            let l = (b[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (h, l) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn mime_of(p: &Path) -> &'static str {
    match p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" | "jsonc" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "ico" => "image/x-icon",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
