# DISABLED at the Rust cutover (not deleted): the container images were built
# in the Go release's job (.github/disabled-channels/release-go-channels.yml),
# which no longer runs, from Go's static `versionator-linux-<arch>` binaries.
# TODO(owner): decide the container images' fate (unpleased-dexterity;
# PARITY.md, "Overnight decisions"): build them from the Rust release's linux
# binaries, or retire them.

# Minimal container for versionator
# Works with Docker, Podman, and other OCI-compliant runtimes

FROM scratch

# Copy the statically-linked binary
# ARG TARGETARCH is automatically set by buildx/buildah
ARG TARGETARCH
COPY versionator-linux-${TARGETARCH} /versionator

# Set the entrypoint
ENTRYPOINT ["/versionator"]
