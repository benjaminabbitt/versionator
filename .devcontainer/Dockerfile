# The development container: the Rust toolchain rust-toolchain.toml names, and
# the tools the gates need (just, cargo-nextest, cargo-deny, lefthook,
# gdb for cherenkov's mutation runs).
FROM debian:trixie

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    curl wget git build-essential ca-certificates gnupg sudo vim nano unzip tar tree zsh \
    just gh gdb jq pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# The developer user, with sudo
RUN groupadd --gid 1000 developer \
    && useradd --uid 1000 --gid developer --shell /bin/zsh --create-home developer \
    && mkdir -p /etc/sudoers.d \
    && echo developer ALL=\(root\) NOPASSWD:ALL > /etc/sudoers.d/developer \
    && chmod 0440 /etc/sudoers.d/developer

USER developer

# rustup, then the pinned toolchain on first use (rust-toolchain.toml)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
ENV PATH="/home/developer/.cargo/bin:$PATH"

RUN cargo install --locked cargo-nextest cargo-deny lefthook

RUN sh -c "$(curl -fsSL https://raw.github.com/ohmyzsh/ohmyzsh/master/tools/install.sh)" "" --unattended \
    && sed -i 's/plugins=(git)/plugins=(git rust)/' ~/.zshrc

WORKDIR /workspace
SHELL ["/bin/zsh", "-c"]
