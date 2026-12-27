# VICE, a mature C64 emulator, for making the reference pictures our video tests
# compare against. See docs/testing.md. Nothing else in the project needs it.
FROM debian:trixie-slim
RUN sed -i 's/^Components: main$/Components: main contrib/' /etc/apt/sources.list.d/debian.sources \
    && apt-get update \
    && apt-get install -y --no-install-recommends vice xvfb xauth libgl1-mesa-dri \
    && rm -rf /var/lib/apt/lists/*
