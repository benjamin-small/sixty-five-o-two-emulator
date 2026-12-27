# VICE, a mature C64 emulator, for making the reference pictures our video tests
# compare against, and ca65 for assembling the test programs. Only
# make-references.sh uses this.
FROM debian:trixie-slim
RUN sed -i 's/^Components: main$/Components: main contrib/' /etc/apt/sources.list.d/debian.sources \
    && apt-get update \
    && apt-get install -y --no-install-recommends cc65 vice xvfb xauth libgl1-mesa-dri
