//! AYANE MC 本地控制台（解耦：不用网页 viewer，本地程序接入控制 MC 身体）。
//!
//! 连 her.js 的本地控制通道 127.0.0.1:3008，发命令 / 读状态：
//!   get        → 读身体状态（位置/血/饱食/渴/冷/效价/活动）
//!   map        → 2D 俯视 ASCII 地图（脚下那层方块，@ = 她自己）
//!   goto x z   → 指挥她走到 (x, z)
//!   stop       → 暂停（身体停下、不决策）
//!   resume     → 恢复自动
//!   clear      → 清除手动目标
//!   quit       → 退出

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

const ADDR: &str = "127.0.0.1:3008";

fn send(stream: &mut TcpStream, payload: &str) -> Option<serde_json::Value> {
    stream.write_all(format!("{payload}\n").as_bytes()).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    serde_json::from_str(line.trim()).ok()
}

fn main() {
    let mut stream = TcpStream::connect(ADDR).expect("连不上本地控制通道（her.js 没启动？）");
    println!("AYANE MC 控制台 · 已连 {ADDR}");
    println!("命令：get / map / auto / chop / craft / place / build / mine / collect / fish / farm / shear / milk / torch / breed / fire / goto <x> <z> / stop / resume / clear / quit\n");
    let stdin = std::io::stdin();
    loop {
        print!("> ");
        std::io::stdout().flush().ok();
        let mut line = String::new();
        if stdin.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let payload = match parts[0] {
            "quit" | "exit" => break,
            "get" => r#"{"cmd":"get"}"#.to_string(),
            "map" => r#"{"cmd":"map"}"#.to_string(),
            "goto" => {
                if parts.len() >= 3 {
                    let x: f64 = parts[1].parse().unwrap_or(0.0);
                    let z: f64 = parts[2].parse().unwrap_or(0.0);
                    format!(r#"{{"cmd":"goto","x":{},"z":{}}}"#, x, z)
                } else {
                    println!("用法：goto <x> <z>");
                    continue;
                }
            }
            "stop" => r#"{"cmd":"stop"}"#.to_string(),
            "resume" => r#"{"cmd":"resume"}"#.to_string(),
            "clear" => r#"{"cmd":"clear"}"#.to_string(),
            "chop" => r#"{"cmd":"chop"}"#.to_string(),
            "craft" => r#"{"cmd":"craft"}"#.to_string(),
            "place" => r#"{"cmd":"place"}"#.to_string(),
            "build" => r#"{"cmd":"build"}"#.to_string(),
            "mine" => r#"{"cmd":"mine"}"#.to_string(),
            "collect" => r#"{"cmd":"collect"}"#.to_string(),
            "fish" => r#"{"cmd":"fish"}"#.to_string(),
            "farm" => r#"{"cmd":"farm"}"#.to_string(),
            "shear" => r#"{"cmd":"shear"}"#.to_string(),
            "milk" => r#"{"cmd":"milk"}"#.to_string(),
            "torch" => r#"{"cmd":"torch"}"#.to_string(),
            "breed" => r#"{"cmd":"breed"}"#.to_string(),
            "fire" => r#"{"cmd":"fire"}"#.to_string(),
            "auto" => r#"{"cmd":"auto"}"#.to_string(),
            _ => {
                println!("未知命令：{}", parts[0]);
                continue;
            }
        };
        match send(&mut stream, &payload) {
            Some(v) => {
                if parts[0] == "map" {
                    // 渲染 2D 俯视地图：每行原样打印。
                    if let Some(grid) = v.get("map").and_then(|m| m.as_array()) {
                        for row in grid {
                            if let Some(s) = row.as_str() {
                                println!("  {s}");
                            }
                        }
                    } else {
                        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    }
                } else {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                }
            }
            None => println!("(无响应 / 连接断开)"),
        }
    }
}
