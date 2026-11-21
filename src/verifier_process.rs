//! 独立 verifier 进程的 IPC 客户端（真实进程边界的"主进程侧"）。
//!
//! 主进程（organism）通过 `VerifierProcess` 启动一个独立的 verifier 子进程，只通过
//! stdin/stdout 请求签名——**主进程地址空间内从未出现私钥字节**。这补上了
//! `DEPLOYMENT-BOUNDARY.md` 说的"拆进程"：把 `sign_credit` 移到独立进程，类型/签名逻辑复用。

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use ed25519_dalek::{Signature, VerifyingKey};

use crate::verifier::CreditProof;

/// 独立 verifier 进程的 IPC 客户端。主进程侧不持私钥。
pub struct VerifierProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    /// 子进程公开的公钥（主进程用它验签，不需要私钥）。
    pub verifying_key: VerifyingKey,
}

impl VerifierProcess {
    /// 启动 verifier 子进程（`exe` = 可执行路径；`seed` = 可选固定种子，None = 真随机）。
    pub fn spawn_with_exe(exe: &str, seed: Option<[u8; 32]>) -> Self {
        let mut cmd = Command::new(exe);
        if let Some(seed) = seed {
            cmd.arg("--seed").arg(hex_encode(&seed));
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd.spawn().expect("启动 verifier 子进程失败");
        let stdin = child.stdin.take().expect("子进程 stdin 未接");
        let mut stdout = BufReader::new(child.stdout.take().expect("子进程 stdout 未接"));

        // 读第一行：公钥。
        let mut line = String::new();
        stdout.read_line(&mut line).expect("读公钥失败");
        let pk: [u8; 32] = hex_decode(line.trim())
            .expect("公钥 hex 非法")
            .try_into()
            .expect("公钥长度错");
        let verifying_key = VerifyingKey::from_bytes(&pk).expect("公钥字节非法");

        Self {
            child,
            stdin,
            stdout,
            verifying_key,
        }
    }

    /// 默认用 `CARGO_BIN_EXE_verifier` 定位子进程二进制（cargo test 集成测试环境）。
    pub fn spawn(seed: Option<[u8; 32]>) -> Self {
        let exe = std::env::var("CARGO_BIN_EXE_verifier")
            .expect("CARGO_BIN_EXE_verifier 未设置（需 cargo test 环境）");
        Self::spawn_with_exe(&exe, seed)
    }

    /// 通过 IPC 请求签名。私钥在子进程内存，本进程不接触。
    pub fn sign_credit(&mut self, amount: f64, nonce: u64) -> CreditProof {
        writeln!(self.stdin, "{amount} {nonce}").expect("写请求失败");
        self.stdin.flush().ok();
        let mut line = String::new();
        self.stdout.read_line(&mut line).expect("读签名失败");
        let sig_bytes: [u8; 64] = hex_decode(line.trim())
            .expect("签名 hex 非法")
            .try_into()
            .expect("签名长度错");
        let signature = Signature::from_bytes(&sig_bytes);
        CreditProof::from_signature(amount, nonce, signature)
    }
}

impl Drop for VerifierProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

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
