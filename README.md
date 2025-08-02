# 🚀 WebSocket Chat Room

A real-time chat application built with Rust and WebSockets, featuring a modern async server and a simple HTML client.

## ✨ Features

- **Real-time messaging** using WebSockets
- **Multi-user support** with user join/leave notifications
- **User list tracking** of online participants
- **Modern Rust async/await** with Tokio runtime
- **Cross-platform** compatibility

## 🛠️ Tech Stack

### Backend
- **Rust** - Systems programming language
- **Tokio** - Async runtime for Rust
- **Axum** - Modern web framework
- **WebSockets** - Real-time communication
- **Serde** - JSON serialization/deserialization
- **UUID** - Unique user identification
- **DashMap** - Concurrent HashMap for user storage

### Frontend
- **HTML5** - Modern web markup
- **JavaScript** - WebSocket client implementation
- **CSS3** - Application styling

## 📋 Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- A modern web browser with WebSocket support

## 🚀 Quick Start

### 1. Clone and Navigate
```bash
git clone https://github.com/code3-dev/rwchat.git
cd rwchat
```

### 2. Install Dependencies
```bash
cargo build
```

### 3. Run the Server
```bash
cargo run
```

The server will start on `http://127.0.0.1:3000`

### 4. Open the Chat Client
Open your web browser and navigate to:
```
http://127.0.0.1:3000
```

## 📁 Project Structure

```
rwchat/
├── src/
│   └── main.rs          # Main server application
├── static/
│   └── index.html       # HTML client
├── Cargo.toml           # Rust dependencies
├── Cargo.lock           # Dependency lock file
└── README.md            # This file
```

## 🔧 Configuration

### Server Settings
The server runs on `127.0.0.1:3000` by default. To change this, modify the bind address in `src/main.rs`:

```rust
let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
    .await
    .unwrap();
```

### WebSocket Endpoint
The WebSocket connection endpoint is available at:
```
ws://127.0.0.1:3000/ws
```

## 📡 API Documentation

### WebSocket Messages

The chat uses JSON messages with a `type` field to distinguish message types:

#### Client to Server Messages

**Join Chat:**
```json
{
  "type": "join",
  "username": "YourUsername"
}
```

**Send Message:**
```json
{
  "type": "message",
  "content": "Hello, world!"
}
```

#### Server to Client Messages

**User Joined:**
```json
{
  "type": "Join",
  "username": "NewUser",
  "user_id": "uuid-string"
}
```

**User Left:**
```json
{
  "type": "Leave",
  "username": "LeftUser",
  "user_id": "uuid-string"
}
```

**Chat Message:**
```json
{
  "type": "Message",
  "username": "Sender",
  "user_id": "uuid-string",
  "content": "Message text"
}
```

**User List Update:**
```json
{
  "type": "UserList",
  "users": [
    {
      "id": "uuid-string",
      "username": "User1"
    }
  ]
}
```

## 🧪 Testing

### Manual Testing
1. Start the server with `cargo run`
2. Open multiple browser tabs/windows to `http://127.0.0.1:3000`
3. Enter different usernames in each tab
4. Send messages and observe real-time communication

### Load Testing
You can test with multiple connections using tools like:
- [wscat](https://github.com/websockets/wscat)
- [Artillery.io](https://artillery.io/)
- Custom WebSocket clients

## 🔨 Development

### Running in Development Mode
```bash
cargo run
```

### Building for Release
```bash
cargo build --release
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## 🚀 Deployment

### Production Build
```bash
cargo build --release
```

The binary will be available at `target/release/rwchat` (or `rwchat.exe` on Windows).

### Docker (Optional)
Create a `Dockerfile`:
```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/rwchat .
COPY --from=builder /app/static ./static
EXPOSE 3000
CMD ["./rwchat"]
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🐛 Troubleshooting

### Common Issues

**Port Already in Use:**
```
Error: Address already in use (os error 10048)
```
Solution: Change the port in `main.rs` or stop the process using port 3000.

**WebSocket Connection Failed:**
- Ensure the server is running
- Check firewall settings
- Verify the WebSocket URL in the HTML client

**Build Errors:**
- Update Rust: `rustup update`
- Clean build: `cargo clean && cargo build`