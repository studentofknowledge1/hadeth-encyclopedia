# Where scripts/build.sh builds the app for Linux: .deb (of which Arch's package is made), .rpm and AppImage. A program runs on
# systems as new as the one it was built on or newer, and an AppImage carries that system's libraries with it, WebKitGTK
# among them; so it is the oldest one that has webkit2gtk-4.1: glibc 2.35, as Debian 12 and Fedora 36 or later have.
FROM node:22-bookworm-slim AS node

FROM ubuntu:22.04
ARG RUST
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential pkg-config curl wget ca-certificates git file patchelf xdg-utils desktop-file-utils \
      libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libdbus-1-dev libssl-dev \
 && rm -rf /var/lib/apt/lists/*
COPY --from=node /usr/local/ /usr/local/
ENV RUSTUP_HOME=/opt/rustup
RUN curl -fsS https://sh.rustup.rs | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST"
ENV RUSTUP_TOOLCHAIN=$RUST PATH=/opt/cargo/bin:$PATH
