use std::{collections::HashMap, sync::Arc, time::Duration};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    net::TcpStream,
    sync::{Mutex, broadcast, mpsc, oneshot},
    time::timeout,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};
use tracing::info;
use tracing::{debug, warn};
use url::Url;

use crate::events::{MopidyEvent, parse_notification};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct Request {
    id: u64,
    method: String,
    params: Value,
    response: oneshot::Sender<Result<Value, String>>,
}

pub(crate) struct RpcClient {
    requests: mpsc::Sender<Request>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
    events: broadcast::Sender<MopidyEvent>,
}

impl RpcClient {
    pub async fn connect(endpoint: &str) -> Result<Self, String> {
        let _url = Url::parse(endpoint).map_err(|e| e.to_string())?;
        let (socket, _) = connect_async(endpoint).await.map_err(|e| e.to_string())?;
        let (requests_tx, requests_rx) = mpsc::channel::<Request>(64);
        let (events_tx, _) = broadcast::channel(128);

        tokio::spawn(connection_task(socket, requests_rx, events_tx.clone()));

        Ok(Self {
            requests: requests_tx,
            next_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            events: events_tx,
        })
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self
            .next_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (response_tx, response_rx) = oneshot::channel();

        self.requests
            .send(Request {
                id,
                method: method.to_owned(),
                params,
                response: response_tx,
            })
            .await
            .map_err(|_| "Mopidy connection task stopped".to_owned())?;

        timeout(Duration::from_secs(10), response_rx)
            .await
            .map_err(|_| format!("Mopidy request timed out: {method}"))?
            .map_err(|_| "Mopidy response channel closed".to_owned())?
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MopidyEvent> {
        self.events.subscribe()
    }
}

async fn connection_task(
    socket: Ws,
    mut requests: mpsc::Receiver<Request>,
    events: broadcast::Sender<MopidyEvent>,
) {
    let (mut writer, mut reader) = socket.split();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    loop {
        tokio::select! {
            request = requests.recv() => {
                let Some(request) = request else { break };
                let payload = json!({
                    "jsonrpc": "2.0",
                    "id": request.id,
                    "method": request.method,
                    "params": request.params,
                });

                pending.lock().await.insert(request.id, request.response);
                if let Err(error) = writer.send(Message::Text(payload.to_string().into())).await {
                    warn!(%error, "Mopidy WebSocket write failed");
                    break;
                }
            }
            message = reader.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<Value>(&text) {
                            Ok(value) => {
                                if let Some(id) = value.get("id").and_then(Value::as_u64) {
                                    if let Some(sender) = pending.lock().await.remove(&id) {
                                        let result = if let Some(error) = value.get("error") {
                                            Err(error.to_string())
                                        } else {
                                            Ok(value.get("result").cloned().unwrap_or(Value::Null))
                                        };
                                        let _ = sender.send(result);
                                    }
                                } else if let Some(method) = value.get("method").and_then(Value::as_str) {
                                    let params = value.get("params").cloned().unwrap_or(Value::Null);
                                    info!("Received mopidy event notification");
                                    let event = parse_notification(method, params);
                                    let _ = events.send(event);
                                }
                            }
                            Err(error) => warn!(%error, "Invalid JSON from Mopidy"),
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if let Err(error) = writer.send(Message::Pong(payload)).await {
                            warn!(%error, "Mopidy pong failed");
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        warn!(%error, "Mopidy WebSocket read failed");
                        break;
                    }
                }
            }
        }
    }

    let mut pending = pending.lock().await;
    for (_, sender) in pending.drain() {
        let _ = sender.send(Err("Mopidy connection closed".to_owned()));
    }
    debug!("Mopidy connection task exited");
}
