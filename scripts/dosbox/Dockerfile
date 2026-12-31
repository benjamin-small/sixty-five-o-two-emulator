# DOSBox, a mature DOS emulator, for checking that our DOS gives programs the same
# answers. Only make-references.sh uses this. DOSBox is GPL, so we compare what comes out and
# never read its code.
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends dosbox
