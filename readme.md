# Rust Raw Epoll HTTP Server

## Description
This project is a single-threaded HTTP server implemented in Rust using raw epoll syscalls. It demonstrates how to build a minimal HTTP server that leverages Linux's epoll interface for efficient event-driven, non-blocking I/O handling without relying on high-level abstractions or external crates.

## Features
- Non-blocking I/O with raw file descriptors
- Event-driven handling using epoll
- Direct use of raw syscalls via `libc`
- Manual memory management with `Box::into_raw` and `Box::from_raw`
- Minimal dependencies for maximum control and performance
- Simple HTTP request parsing and response generation

## Requirements
- Rust installed (https://www.rust-lang.org/tools/install)
- Linux operating system with epoll support (most modern Linux distributions)

## Setup & Build
1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd <repository-directory>
   ```
2. Build the project in release mode:
   ```bash
   cargo build --release
   ```
3. Run the compiled binary:
   ```bash
   ./target/release/<binary-name>
   ```

## Usage
Run the server binary, which will start listening on a configured port (usually 8080). You can test the server using `curl`:

```bash
curl http://localhost:8080/
```

You should receive a simple HTTP response from the server.

## Deployment
### Running as a systemd Service
Create a systemd service file `/etc/systemd/system/rust-epoll-server.service`:

```ini
[Unit]
Description=Rust Raw Epoll HTTP Server
After=network.target

[Service]
Type=simple
ExecStart=/path/to/your/binary
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

Enable and start the service:

```bash
sudo systemctl enable rust-epoll-server
sudo systemctl start rust-epoll-server
```

### Running with Docker

Build a Docker image:

```dockerfile
FROM rust:latest

WORKDIR /app
COPY . .

RUN cargo build --release

EXPOSE 8080

CMD ["./target/release/raw-epoll-http-server"]
```

Build and run the Docker container:

```bash
docker build -t rust-epoll-server .
```

Run the container:

```bash
docker run -p 8080:8080 rust-epoll-server
```

## Development Notes
- The server uses epoll for efficient I/O multiplexing, allowing it to handle multiple connections without blocking.
- Epoll is used in edge-triggered mode to minimize the number of system calls and improve performance.
- Connections are managed manually, with raw pointers used to track connection state, requiring careful memory management.
- The server currently runs single-threaded but could be extended to multi-threaded or multi-process architectures.
- Future improvements include adding support for macOS using kqueue, more robust HTTP parsing, and enhanced error handling.

## License
MIT License
