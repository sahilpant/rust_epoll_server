FROM rust:1.78-slim

# Install required build tools and dependencies
RUN apt-get update && \
    apt-get install -y sudo build-essential pkg-config libssl-dev clang lldb lld && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/*

# Create a non-root user (required by VS Code devcontainers)
RUN useradd -m vscode && echo "vscode ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers

USER vscode
WORKDIR /workspace