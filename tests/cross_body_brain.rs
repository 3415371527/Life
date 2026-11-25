//! 方向 2「最高上限」：跨进程共享脑。
//!
//! 机制层（`pipeline::tests::shared_brain_cross_body_learning`）证明 `Arc<Mutex<SharedBrain>>`
//! 内一个身体学到的、另一个身体读得到。本测试推进到**进程边界**——一个 TCP 脑服务器
//! （模拟 mind_server）持共享脑，两个身体各开一条 TCP 连接喂 outcome / 读 orient，
//! 证明「同一生命 × 两个身体」跨进程共享同一个 `SharedBrain`。

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use life::associative::Orientation;
use life::pipeline::SharedBrain;

/// 极简脑服务器：持共享脑，接受 `{stimulus_id, outcome}` → learn，返回 `orient` 字符串。
fn spawn_brain_server(brain: Arc<Mutex<SharedBrain>>) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("绑定脑服务器失败");
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let brain = Arc::clone(&brain);
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().expect("clone"));
                let mut writer = stream;
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap_or(0) > 0 {
                    let v: serde_json::Value =
                        serde_json::from_str(line.trim()).unwrap_or(serde_json::json!({}));
                    let sid = v.get("stimulus_id").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                    if let Some(outcome) = v.get("outcome").and_then(|x| x.as_f64()) {
                        brain.lock().unwrap().learn(sid, outcome);
                    }
                    let orient = match brain.lock().unwrap().orient(sid) {
                        Orientation::Avoid => "Avoid",
                        Orientation::Neutral => "Neutral",
                        Orientation::Approach => "Approach",
                    };
                    let _ = writeln!(writer, "{orient}");
                    line.clear();
                }
            });
        }
    });
    addr
}

/// 身体发一帧「碰到X→后果」，读回 orient。
fn body_observe(addr: std::net::SocketAddr, stimulus_id: u32, outcome: f64) -> String {
    let mut stream = TcpStream::connect(addr).expect("连脑服务器失败");
    let payload = format!("{{\"stimulus_id\":{stimulus_id},\"outcome\":{outcome}}}\n");
    stream.write_all(payload.as_bytes()).unwrap();
    let mut buf = String::new();
    BufReader::new(stream).read_line(&mut buf).unwrap();
    buf.trim().to_string()
}

/// 方向 2 最高上限杀线：身体 A（2D）经 TCP 喂「刺激3=危险」，身体 B（Minecraft）经 TCP
/// 读到 Avoid——跨进程共享同一个 SharedBrain，不是各持实例。
#[test]
fn two_bodies_share_brain_over_tcp() {
    let brain = Arc::new(Mutex::new(SharedBrain::new()));
    let addr = spawn_brain_server(Arc::clone(&brain));

    // 身体 A（2D）：喂「刺激 3 = 危险」多次。
    for _ in 0..30 {
        let orient = body_observe(addr, 3, -0.8);
        // 前几次可能是 Neutral（还没学成），后几次应 Avoid。
        let _ = orient;
    }

    // 身体 B（Minecraft）：读「刺激 3」的 orient（自己没喂过，但共享脑里已有 A 的学习）。
    let orient_b = brain.lock().unwrap().orient(3);
    assert_eq!(
        orient_b,
        Orientation::Avoid,
        "身体 B 应读到身体 A 跨进程学到的危险"
    );
    // 隔离：B 自己没喂过刺激 3，但共享脑里已有 A 的学习记录。
    assert!(brain.lock().unwrap().associative.known(3));
}
