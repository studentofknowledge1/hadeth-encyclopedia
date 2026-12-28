# Where scripts/build.sh builds the installer for Windows, with the gnu target: mingw-w64 and NSIS
# 3.11 of Debian 13. Nothing here asks for a licence of Microsoft's to be accepted.
FROM node:22-trixie-slim
ARG RUST
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential pkg-config curl ca-certificates git gcc-mingw-w64-x86-64-win32 g++-mingw-w64-x86-64-win32 nsis \
 && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup
RUN curl -fsS https://sh.rustup.rs | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path --profile minimal \
      --default-toolchain "$RUST" --target x86_64-pc-windows-gnu
ENV RUSTUP_TOOLCHAIN=$RUST PATH=/opt/cargo/bin:$PATH
