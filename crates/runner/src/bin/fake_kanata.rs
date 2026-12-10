//! A stand-in for kanata used by tests and for UI work on machines without
//! kanata. It speaks the same CLI flags and TCP protocol but grabs no devices.
//!
//! Behaviour is controlled by markers in the config file:
//! `;; fake:exit=N` exits with code N right after start,
//! `;; fake:old-protocol` behaves like kanata < 1.11 (no Hello, no ReloadResult),
//! `;; fake:bad` makes the next reload fail.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use kanata_tcp_protocol::{ClientMessage, ServerMessage, ServerResponse};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};

struct World {
    cfg: PathBuf,
    layers: Vec<String>,
    current: String,
    old_protocol: bool,
}

fn layers_of(text: &str) -> Vec<String> {
    text.split("(deflayer ")
        .skip(1)
        .filter_map(|rest| rest.split_whitespace().next())
        .map(|n| n.trim_end_matches(')').to_owned())
        .collect()
}

fn marker(text: &str, name: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(";; fake:"))
        .find_map(|m| {
            m.strip_prefix(name)
                .map(|v| v.trim_start_matches('=').trim().to_owned())
        })
}

async fn send(w: &mut tokio::net::tcp::OwnedWriteHalf, bytes: Vec<u8>) {
    let _ = w.write_all(&bytes).await;
}

async fn client(stream: TcpStream, world: Arc<Mutex<World>>, bus: broadcast::Sender<Vec<u8>>) {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    let mut rx = bus.subscribe();
    loop {
        tokio::select! {
            Ok(bytes) = rx.recv() => send(&mut write, bytes).await,
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return };
                let Ok(msg) = serde_json::from_str::<ClientMessage>(&line) else {
                    send(&mut write, ServerResponse::Error { msg: "bad message".into() }.as_bytes()).await;
                    continue;
                };
                let mut w = world.lock().await;
                match msg {
                    ClientMessage::Hello {} if !w.old_protocol => {
                        let m = ServerMessage::HelloOk { version: "1.11.0-fake".into(), protocol: 1, capabilities: vec!["reload".into()] };
                        send(&mut write, m.as_bytes()).await;
                    }
                    ClientMessage::RequestLayerNames {} => {
                        send(&mut write, ServerMessage::LayerNames { names: w.layers.clone() }.as_bytes()).await;
                    }
                    ClientMessage::RequestCurrentLayerName {} => {
                        send(&mut write, ServerMessage::CurrentLayerName { name: w.current.clone() }.as_bytes()).await;
                    }
                    ClientMessage::ChangeLayer { new } => {
                        if w.layers.contains(&new) {
                            w.current.clone_from(&new);
                            println!("entered layer: {new}");
                            let _ = bus.send(ServerMessage::LayerChange { new }.as_bytes());
                        } else {
                            send(&mut write, ServerResponse::Error { msg: format!("unknown layer {new}") }.as_bytes()).await;
                        }
                    }
                    ClientMessage::Reload { wait, .. } => {
                        let text = std::fs::read_to_string(&w.cfg).unwrap_or_default();
                        let ok = marker(&text, "bad").is_none();
                        if ok {
                            w.layers = layers_of(&text);
                            eprintln!("\x1b[32m[INFO]\x1b[0m config reloaded");
                            let _ = bus.send(ServerMessage::ConfigFileReload { new: w.cfg.display().to_string() }.as_bytes());
                        } else {
                            eprintln!("\x1b[31m[ERROR]\x1b[0m failed to parse config");
                        }
                        if wait == Some(true) && !w.old_protocol {
                            send(&mut write, ServerMessage::ReloadResult { ok, timeout_ms: None }.as_bytes()).await;
                        } else if !ok {
                            send(&mut write, ServerResponse::Error { msg: "failed to parse config".into() }.as_bytes()).await;
                        }
                    }
                    _ => send(&mut write, ServerResponse::Ok.as_bytes()).await,
                }
            }
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("kanata 1.11.0-fake");
        return;
    }
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let Some(cfg) = value("--cfg").map(PathBuf::from) else {
        eprintln!("[ERROR] no --cfg given");
        std::process::exit(1);
    };
    let Ok(text) = std::fs::read_to_string(&cfg) else {
        eprintln!("[ERROR] cannot read {}", cfg.display());
        std::process::exit(1);
    };
    println!("\x1b[32m[INFO]\x1b[0m kanata v1.11.0-fake starting");
    if let Some(code) = marker(&text, "exit").and_then(|c| c.parse::<i32>().ok()) {
        tokio::time::sleep(Duration::from_millis(30)).await;
        eprintln!("[ERROR] simulated failure, exiting with {code}");
        std::process::exit(code);
    }

    let layers = layers_of(&text);
    let world = Arc::new(Mutex::new(World {
        cfg,
        current: layers.first().cloned().unwrap_or_else(|| "base".into()),
        layers,
        old_protocol: marker(&text, "old-protocol").is_some(),
    }));

    let addr = value("--port").unwrap_or_else(|| "127.0.0.1:4039".into());
    let addr = if addr.contains(':') { addr } else { format!("127.0.0.1:{addr}") };
    // Kanata takes a moment to start listening; imitate that.
    tokio::time::sleep(Duration::from_millis(100)).await;
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[ERROR] could not bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    println!("[INFO] listening on {addr}");
    let (bus, _) = broadcast::channel(64);
    loop {
        if let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(client(stream, world.clone(), bus.clone()));
        }
    }
}
