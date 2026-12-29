# Where scripts/build-android.sh builds the app for Android, and where it is tried in the emulator: two stages, so that a machine
# that only builds takes the first alone (about a third of the size):
#   build      Google's SDK and NDK, the JDK and Rust's Android targets
#   emulator   the same, the emulator and the system images it starts (scripts/android-emulator.sh)
# Google's packages are under its Android SDK licence, which is accepted here for whoever makes the image. Nothing of them goes
# into the app but the NDK's own start-up code. Every one of them has its version in its name; those that sdkmanager gives only as
# "the latest" are fetched by their file's name and checked. The command line tools are of the last kind that does the work itself:
# the later ones fetch another program at each run, and tell Google what was run.
FROM node:22-trixie-slim AS build
ARG RUST
ARG COMMAND_LINE_TOOLS=13114758 COMMAND_LINE_TOOLS_SHA256=7ec965280a073311c339e571cd5de778b9975026cfcbe79f2b1cdcb1e15317ee
ARG PLATFORM_TOOLS=37.0.3 PLATFORM_TOOLS_SHA256=214548146cadb2ca3508143d8a1d4be4c59de5bb837253e3ede89ed74cf450d1
# the platforms: the app's, and that of Tauri's own library in it
ARG PLATFORM=37.0 PLATFORM_OF_TAURI=36 BUILD_TOOLS=36.0.0 NDK=28.2.13676358
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential pkg-config curl ca-certificates git unzip zip openjdk-21-jdk-headless \
 && rm -rf /var/lib/apt/lists/*
ENV JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64 ANDROID_HOME=/opt/android NDK_HOME=/opt/android/ndk/$NDK
RUN mkdir -p $ANDROID_HOME/cmdline-tools && cd /tmp \
 && curl -fsS -o tools.zip https://dl.google.com/android/repository/commandlinetools-linux-${COMMAND_LINE_TOOLS}_latest.zip \
 && curl -fsS -o platform-tools.zip https://dl.google.com/android/repository/platform-tools_r$PLATFORM_TOOLS-linux.zip \
 && printf '%s  %s\n' "$COMMAND_LINE_TOOLS_SHA256" tools.zip "$PLATFORM_TOOLS_SHA256" platform-tools.zip | sha256sum --check \
 && unzip -q tools.zip && mv cmdline-tools $ANDROID_HOME/cmdline-tools/latest \
 && unzip -q platform-tools.zip -d $ANDROID_HOME && rm tools.zip platform-tools.zip \
 && (yes || true) | $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager --licenses > /dev/null \
 && $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager "platforms;android-$PLATFORM" "platforms;android-$PLATFORM_OF_TAURI" \
      "build-tools;$BUILD_TOOLS" "ndk;$NDK" > /dev/null \
 && chmod -R a+rX $ANDROID_HOME   # the NDK comes as its owner's alone, and the build is not root's
ENV RUSTUP_HOME=/opt/rustup
RUN curl -fsS https://sh.rustup.rs | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path --profile minimal \
      --default-toolchain "$RUST" --target aarch64-linux-android --target x86_64-linux-android
ENV RUSTUP_TOOLCHAIN=$RUST \
    PATH=/opt/cargo/bin:$ANDROID_HOME/build-tools/$BUILD_TOOLS:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH

FROM build AS emulator
ARG EMULATOR=16970787 EMULATOR_SHA256=a4405349d8a9c52136ab7861e5331dc40e85574bd91cb8889a298a2ff4c52e26
# the newest Android and an old one
ARG IMAGES="system-images;android-37.0;default;x86_64 system-images;android-29;default;x86_64"
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      libpulse0 libnss3 libx11-6 libxcb1 libx11-xcb1 libxext6 libxi6 libxkbfile1 libxcomposite1 libxdamage1 libxrandr2 libxtst6 \
      libasound2t64 libgl1 libdbus-1-3 libdrm2 libgbm1 libbsd0 libice6 libsm6 procps \
 && rm -rf /var/lib/apt/lists/*
RUN cd /tmp && curl -fsS -o emulator.zip https://dl.google.com/android/repository/emulator-linux_x64-$EMULATOR.zip \
 && printf '%s  emulator.zip\n' "$EMULATOR_SHA256" | sha256sum --check \
 && unzip -q emulator.zip -d $ANDROID_HOME && rm emulator.zip
# sdkmanager does not know the emulator that is there, and puts its own latest beside it
RUN for image in $IMAGES; do sdkmanager "$image" > /dev/null || exit 1; done \
 && rm -rf $ANDROID_HOME/emulator-2 && chmod -R a+rX $ANDROID_HOME/system-images $ANDROID_HOME/emulator
ENV PATH=$ANDROID_HOME/emulator:$PATH
