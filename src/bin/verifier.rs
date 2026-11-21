//! verifier 子进程：独立进程持有 ed25519 私钥，通过 stdin/stdout 响应签名请求。
//!
//! 这是"真实进程边界"的落地：私钥只在这个进程的地址空间内，主进程（organism）只能
//! 通过 IPC（stdin/stdout）请求签名，**拿不到私钥字节**。
//!
//! 协议：
//! - stdout 第一行：公钥 hex（64 字符）。
//! - 之后 stdin 每行 `amount nonce`，stdout 输出对应签名 hex（128 字符）。

use std::io::{self, BufRead, Write};

use ed25519_dalek::{Signer, SigningKey};
use life::verifier::credit_message;

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn main() {
    // 可选 --seed <64 hex>（32 字节），默认 OsRng 真随机。
    let args: Vec<String> = std::env::args().collect();
    let signing_key = match args.iter().position(|a| a == "--seed") {
        Some(pos) => {
            let hex = &args[pos + 1];
            let seed: [u8; 32] = hex_decode(hex).expect("seed 非法").try_into().expect("seed 长度错");
            SigningKey::from_bytes(&seed)
        }
        None => SigningKey::generate(&mut rand::rngs::OsRng),
    };

    // 输出公钥（主进程据此验签）。
    println!("{}", hex_encode(signing_key.verifying_key().as_bytes()));
    io::stdout().flush().ok();

    // 循环响应签名请求。
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 2 {
            continue;
        }
        let (Ok(amount), Ok(nonce)) = (parts[0].parse::<f64>(), parts[1].parse::<u64>()) else {
            continue;
        };
        let msg = credit_message(amount, nonce);
        let sig = signing_key.sign(&msg);
        println!("{}", hex_encode(&sig.to_bytes()));
        io::stdout().flush().ok();
    }
}
