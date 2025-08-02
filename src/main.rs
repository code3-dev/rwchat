use axum::{
    extract::{ws::WebSocketUpgrade, State},
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use axum::extract::ws::{Message, WebSocket};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tracing::{info, warn};
use uuid::Uuid;

// Message types for the chat
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
enum ChatMessage {
    Join { username: String, user_id: String },
    Leave { username: String, user_id: String },
    Message { username: String, user_id: String, content: String },
    UserList { users: Vec<User> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: String,
    username: String,
}

// Shared application state
#[derive(Clone)]
struct AppState {
    // Store active users
    users: Arc<DashMap<String, User>>,
    // Broadcast channel for messages
    tx: broadcast::Sender<ChatMessage>,
}

impl AppState {
    fn new() -> Self {
        let (tx, _rx) = broadcast::channel(1000);
        Self {
            users: Arc::new(DashMap::new()),
            tx,
        }
    }

    fn add_user(&self, user: User) {
        self.users.insert(user.id.clone(), user.clone());
        let user_list = self.get_user_list();
        let _ = self.tx.send(ChatMessage::UserList { users: user_list });
        let _ = self.tx.send(ChatMessage::Join {
            username: user.username,
            user_id: user.id,
        });
    }

    fn remove_user(&self, user_id: &str) {
        if let Some((_, user)) = self.users.remove(user_id) {
            let user_list = self.get_user_list();
            let _ = self.tx.send(ChatMessage::UserList { users: user_list });
            let _ = self.tx.send(ChatMessage::Leave {
                username: user.username,
                user_id: user.id,
            });
        }
    }

    fn get_user_list(&self) -> Vec<User> {
        self.users.iter().map(|entry| entry.value().clone()).collect()
    }

    fn broadcast_message(&self, user_id: &str, content: String) {
        if let Some(user) = self.users.get(user_id) {
            let _ = self.tx.send(ChatMessage::Message {
                username: user.username.clone(),
                user_id: user.id.clone(),
                content,
            });
        }
    }
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let app_state = AppState::new();

    // Build our application with routes
    let app = Router::new()
        .route("/", get(serve_index))
        .route("/ws", get(websocket_handler))
        .nest_service("/static", ServeDir::new("static"))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    
    info!("🚀 Chat server running on http://127.0.0.1:3000");
    
    axum::serve(listener, app).await.unwrap();
}

// Serve the main HTML page
async fn serve_index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

// WebSocket upgrade handler
async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| websocket_connection(socket, state))
}

// Handle individual WebSocket connections
async fn websocket_connection(socket: WebSocket, state: AppState) {
    let user_id = Uuid::new_v4().to_string();
    let mut rx = state.tx.subscribe();
    
    let (mut sender, mut receiver) = socket.split();
    
    // Task to handle incoming messages from this client
    let tx_task = {
        let state = state.clone();
        let user_id = user_id.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = receiver.next().await {
                if let Ok(msg) = msg.to_text() {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(msg) {
                        match parsed["type"].as_str() {
                            Some("join") => {
                                if let Some(username) = parsed["username"].as_str() {
                                    let user = User {
                                        id: user_id.clone(),
                                        username: username.to_string(),
                                    };
                                    state.add_user(user);
                                    info!("User {} joined with ID {}", username, user_id);
                                }
                            }
                            Some("message") => {
                                if let Some(content) = parsed["content"].as_str() {
                                    state.broadcast_message(&user_id, content.to_string());
                                }
                            }
                            _ => warn!("Unknown message type: {:?}", parsed["type"]),
                        }
                    }
                }
            }
        })
    };

    // Task to handle outgoing messages to this client
    let rx_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json_msg = serde_json::to_string(&msg).unwrap();
            if sender.send(Message::Text(json_msg)).await.is_err() {
                break;
            }
        }
    });

    // Wait for either task to complete (which means the connection is closed)
    tokio::select! {
        _ = tx_task => {},
        _ = rx_task => {},
    }

    // Clean up: remove user from active users
    state.remove_user(&user_id);
    info!("User {} disconnected", user_id);
}

// Add the necessary import for stream splitting
use futures_util::{SinkExt, StreamExt};
