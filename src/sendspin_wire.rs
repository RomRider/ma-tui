//! Current Sendspin message names for a library that still sends the old ones.
//!
//! `sendspin` 0.4 predates the protocol's 1.0 release candidates. The server in
//! Music Assistant 2.11 accepts its messages but logs each of these:
//!
//! - `client/hello` lists the player's commands, which `client/state` does now;
//! - `client/state` has `state`, now `available`;
//! - the static delay is now the output delay, in `client/state` and in
//!   `server/command`.
//!
//! The relay here sits between the socket and the library and renames them. It
//! can go once the library speaks the current protocol. Audio passes unchanged:
//! the server frames it in the old way for every unencrypted client.
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, DuplexStream};
use tokio_tungstenite::{
    tungstenite::{
        protocol::{Role, WebSocketConfig},
        Error, Message,
    },
    WebSocketStream,
};

/// The first API schema of Music Assistant 2.11. Older servers do not know the
/// current names.
pub(crate) const SCHEMA: u32 = 133;

/// What the messages to the server have said so far.
struct Outgoing {
    /// The commands taken out of the hello, to go into the state.
    commands: Vec<Value>,
    available: bool,
}

impl Default for Outgoing {
    fn default() -> Self {
        Self {
            commands: Vec::new(),
            available: true,
        }
    }
}

impl Outgoing {
    /// The message as the server wants it, or `None` to send it as it is.
    fn translate(&mut self, text: &str) -> Option<String> {
        let mut message: Value = serde_json::from_str(text).ok()?;
        let kind = message["type"].as_str()?.to_owned();
        let payload = message.get_mut("payload")?.as_object_mut()?;
        match kind.as_str() {
            "client/hello" => {
                let support = payload.get_mut("player@v1_support")?.as_object_mut()?;
                if let Value::Array(commands) = support.remove("supported_commands")? {
                    self.commands = commands;
                }
            }
            "client/state" => {
                if let Some(state) = payload.remove("state") {
                    self.available = state != "external_source";
                }
                // Required in every message, also when it has not changed.
                payload.insert("available".into(), self.available.into());
                if let Some(player) = payload.get_mut("player").and_then(Value::as_object_mut) {
                    if let Some(delay) = player.remove("static_delay_ms") {
                        player.insert("output_delay_ms".into(), delay);
                    }
                    if let Some(Value::Array(commands)) = player.get_mut("supported_commands") {
                        for command in commands.iter_mut() {
                            if *command == "set_static_delay" {
                                *command = json!("set_output_delay");
                            }
                        }
                        commands.extend(self.commands.iter().cloned());
                    }
                }
            }
            _ => return None,
        }
        Some(message.to_string())
    }
}

/// A server message as the library knows it, or `None` to pass it as it is.
fn incoming(text: &str) -> Option<String> {
    // Most messages are not commands, so do not parse those.
    if !text.contains("set_output_delay") {
        return None;
    }
    let mut message: Value = serde_json::from_str(text).ok()?;
    if message["type"] != "server/command" {
        return None;
    }
    let player = message["payload"].get_mut("player")?.as_object_mut()?;
    if player.get("command")? != "set_output_delay" {
        return None;
    }
    player.insert("command".into(), "set_static_delay".into());
    let delay = player.remove("output_delay_ms")?;
    player.insert("static_delay_ms".into(), delay);
    Some(message.to_string())
}

/// Pass messages on until either side closes or fails.
async fn pass(
    mut from: impl Stream<Item = Result<Message, Error>> + Unpin,
    to: &mut (impl Sink<Message, Error = Error> + Unpin),
    mut translate: impl FnMut(&str) -> Option<String>,
) {
    while let Some(Ok(message)) = from.next().await {
        let message = match message {
            Message::Text(text) => match translate(&text) {
                Some(text) => Message::text(text),
                None => Message::Text(text),
            },
            // Each side answers its own pings.
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Close(_) => return,
            message => message,
        };
        if to.send(message).await.is_err() {
            return;
        }
    }
}

/// Put the relay in front of `socket`. It ends, and closes the socket, when the
/// stream returned here is closed or dropped. The task ends once what was sent
/// before that has reached the server.
pub(crate) async fn relay<S>(
    socket: WebSocketStream<S>,
    config: WebSocketConfig,
) -> (WebSocketStream<DuplexStream>, tokio::task::JoinHandle<()>)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    const CLOSING: Duration = Duration::from_secs(1);
    let (library, near) = tokio::io::duplex(256 * 1024);
    let task = tokio::spawn(async move {
        let near = WebSocketStream::from_raw_socket(near, Role::Server, Some(config)).await;
        let (mut to_server, from_server) = socket.split();
        let (mut to_library, from_library) = near.split();
        let mut outgoing = Outgoing::default();
        tokio::select! {
            () = pass(from_library, &mut to_server, |text| outgoing.translate(text)) => {}
            () = pass(from_server, &mut to_library, incoming) => {}
        }
        let _ = tokio::time::timeout(CLOSING, async {
            tokio::join!(to_server.close(), to_library.close())
        })
        .await;
    });
    let library = WebSocketStream::from_raw_socket(library, Role::Client, Some(config)).await;
    (library, task)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(outgoing: &mut Outgoing, message: Value) -> Value {
        let text = message.to_string();
        outgoing
            .translate(&text)
            .map_or(message, |text| serde_json::from_str(&text).unwrap())
    }

    #[test]
    fn commands_move_from_the_hello_to_the_state() {
        let mut outgoing = Outgoing::default();
        let hello = sent(
            &mut outgoing,
            json!({"type": "client/hello", "payload": {"client_id": "a", "player@v1_support":
                {"buffer_capacity": 5, "supported_commands": ["volume", "mute"]}}}),
        );
        assert_eq!(
            hello,
            json!({"type": "client/hello", "payload": {"client_id": "a", "player@v1_support":
                {"buffer_capacity": 5}}})
        );
        let player = json!({"volume": 30, "muted": false, "static_delay_ms": 12,
            "supported_commands": ["set_static_delay"]});
        let expected = json!({"volume": 30, "muted": false, "output_delay_ms": 12,
            "supported_commands": ["set_output_delay", "volume", "mute"]});
        // Each state is complete, whichever came before it.
        for (state, available) in [
            (Some("synchronized"), true),
            (None, true),
            (Some("external_source"), false),
            (None, false),
        ] {
            let mut payload = json!({"player": player});
            if let Some(state) = state {
                payload["state"] = state.into();
            }
            assert_eq!(
                sent(
                    &mut outgoing,
                    json!({"type": "client/state", "payload": payload})
                ),
                json!({"type": "client/state",
                    "payload": {"available": available, "player": expected}})
            );
        }
    }

    #[test]
    fn other_messages_pass_unchanged() {
        let mut outgoing = Outgoing::default();
        for text in [
            r#"{"type":"client/time","payload":{"client_transmitted":1}}"#,
            r#"{"type":"client/goodbye","payload":{"reason":"shutdown"}}"#,
            "not json",
        ] {
            assert!(outgoing.translate(text).is_none());
        }
        for text in [
            r#"{"type":"server/command","payload":{"player":{"command":"volume","volume":3}}}"#,
            r#"{"type":"group/update","payload":{"group_name":"set_output_delay"}}"#,
        ] {
            assert!(incoming(text).is_none());
        }
    }

    #[test]
    fn a_delay_command_reaches_the_library_under_its_old_name() {
        let text = incoming(
            r#"{"type":"server/command","payload":{"player":{"command":"set_output_delay","output_delay_ms":80}}}"#,
        );
        assert_eq!(
            serde_json::from_str::<Value>(&text.unwrap()).unwrap(),
            json!({"type": "server/command", "payload": {"player":
                {"command": "set_static_delay", "static_delay_ms": 80}}})
        );
    }
}
