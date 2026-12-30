# The system CI runs on, with the tools its checks need.
FROM mcr.microsoft.com/devcontainers/base:ubuntu-24.04

RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        build-essential pkg-config libasound2-dev python3-venv \
    && rm -rf /var/lib/apt/lists/*

COPY --from=ghcr.io/astral-sh/uv:latest /uv /uvx /usr/local/bin/

USER vscode
ENV PATH=/home/vscode/.local/bin:/home/vscode/.cargo/bin:$PATH

RUN curl --proto '=https' -fsSL https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path --profile minimal --component clippy,rustfmt,rust-src \
    && cargo install cargo-audit --version 0.22.2 --locked \
    && rm -rf ~/.cargo/registry ~/.cargo/git

RUN curl -fsSL https://claude.ai/install.sh | bash

# A new volume takes the owner of the directory it is mounted on, so these have
# to exist here. Without them the volumes would belong to root.
RUN mkdir -p ~/.claude ~/.config/gh ~/.config/ma-tui ~/.cargo/registry ~/.cargo/git ~/.history \
    && echo 'HISTFILE=~/.history/bash' >> ~/.bashrc \
    && echo 'HISTFILE=~/.history/zsh' >> ~/.zshrc
