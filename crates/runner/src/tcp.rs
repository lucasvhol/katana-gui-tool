//! Connection to kanata's TCP server: newline-delimited JSON.
//!
//! One task per kanata generation. It keeps reconnecting while the process
//! lives (kanata needs a moment to bind its port after starting).

use std::time::Duration;

use kanata_tcp_protocol::{ClientMessage, ServerMessage, ServerResponse};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::supervisor::Msg;

const RETRY: Duration = Duration::from_millis(250);

/// What a line from kanata turned out to be.
#[derive(Debug)]
pub(crate) enum Incoming {
    Message(ServerMessage),
    /// `{"status":"Error","msg":...}` reply to a command.
    CommandError(String),
}

pub(crate) fn parse_line(line: &str) -> Option<Incoming> {
    if let Ok(m) = serde_json::from_str::<ServerMessage>(line) {
        return Some(Incoming::Message(m));
    }
    match serde_json::from_str::<ServerResponse>(line) {
        Ok(ServerResponse::Error { msg }) => Some(Incoming::CommandError(msg)),
        _ => None, // `{"status":"Ok"}` and unknown future messages
    }
}

pub(crate) fn spawn(port: u16, generation: u64, to_actor: mpsc::Sender<Msg>) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let Ok(stream) = TcpStream::connect(("127.0.0.1", port)).await else {
                tokio::time::sleep(RETRY).await;
                continue;
            };
            let _ = stream.set_nodelay(true);
            let (read, mut write) = stream.into_split();
            let (tx, mut rx) = mpsc::channel::<ClientMessage>(32);

            if to_actor.send(Msg::TcpUp { generation, tx }).await.is_err() {
                return;
            }

            let writer = tokio::spawn(async move {
                while let Some(msg) = rx.recv().await {
                    let Ok(mut bytes) = serde_json::to_vec(&msg) else { continue };
                    bytes.push(b'\n');
                    if write.write_all(&bytes).await.is_err() {
                        break;
                    }
                }
            });

            let mut lines = BufReader::new(read).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(incoming) = parse_line(&line) {
                    if to_actor.send(Msg::Tcp { generation, incoming }).await.is_err() {
                        writer.abort();
                        return;
                    }
                }
            }

            writer.abort();
            if to_actor.send(Msg::TcpDown { generation }).await.is_err() {
                return;
            }
            tokio::time::sleep(RETRY).await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_messages_and_errors() {
        assert!(matches!(
            parse_line(r#"{"LayerChange":{"new":"nav"}}"#),
            Some(Incoming::Message(ServerMessage::LayerChange { new })) if new == "nav"
        ));
        assert!(matches!(
            parse_line(r#"{"status":"Error","msg":"bad"}"#),
            Some(Incoming::CommandError(m)) if m == "bad"
        ));
        assert!(parse_line(r#"{"status":"Ok"}"#).is_none());
        assert!(parse_line(r#"{"SomethingNew":{}}"#).is_none());
    }
}
