//! Minecraft 情感反射 + 身份联想服务（mind_server）：Rust 侧的 IPC 桥，也是**共享脑**。
//!
//! 监听 TCP `127.0.0.1:17322`，NDJSON 协议：每行一个 `Observation` 请求 → 每行一个 `Response`。
//! Node 侧（her.js）每次决策帧连过来调一次。**情绪/性格/本能映射永不离开 Rust**（codex 命题D 承重杀线）。
//! 主循环不碰 LLM/像素（命题A/B 承重杀线）。
//!
//! 方向 2「跨身体状态共享」落点：这里持**一个 `SharedBrain`**（associative + consolidation），
//! 被所有连接的身体（Minecraft her.js、2D observatory）共同喂 outcome、共同读预测——
//! 一个身体学到的身份联想，另一个身体读得到（同一生命，不是各自独立脑）。
//! - 请求可带 `stimulus_id` + `outcome`：服务端 `SharedBrain.learn` 熏习联想。
//! - 决策用 `decide_oriented`（学到的危险刺激 → 无可见威胁也逃 = 行为层读身份）。

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use life::minecraft_mind::{decide_oriented, McAction, Observation, Response};
use life::pipeline::SharedBrain;

const ADDR: &str = "127.0.0.1:17322";

fn main() {
    let listener = TcpListener::bind(ADDR).expect("绑定情感反射服务端口失败（是否已被占用？）");
    println!("[mind-server] 监听 {ADDR}（共享脑 SharedBrain 已接）");
    let brain = Arc::new(Mutex::new(SharedBrain::new()));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let brain = Arc::clone(&brain);
        std::thread::spawn(move || handle(stream, brain));
    }
}

fn handle(stream: TcpStream, brain: Arc<Mutex<SharedBrain>>) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut writer = stream;
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break, // EOF / 连接关闭
            Ok(_) => {}
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v = match serde_json::from_str::<serde_json::Value>(line) {
            Ok(v) => v,
            Err(_) => {
                let _ = writeln!(writer, "{}", default_response().to_json());
                let _ = writer.flush();
                continue;
            }
        };
        // 学习：请求带 outcome（上次动作后果）+ stimulus_id → 喂进共享脑。
        let sid = v.get("stimulus_id").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        if let Some(outcome) = v.get("outcome").and_then(|x| x.as_f64()) {
            brain.lock().unwrap().learn(sid, outcome);
        }
        // 决策：身份联想（读共享脑的预测）+ 基础反射。
        let resp = match Observation::from_json(&v) {
            Some(o) => decide_oriented(&o, &brain.lock().unwrap().associative),
            None => default_response(),
        };
        let _ = writeln!(writer, "{}", resp.to_json());
        let _ = writer.flush();
    }
}

fn default_response() -> Response {
    Response {
        goal: "rest".to_string(),
        valence: 0.0,
        arousal: 0.0,
        curiosity: 0.0,
        fear: 0.0,
        preferred_food: None,
        action: McAction::Rest,
    }
}
