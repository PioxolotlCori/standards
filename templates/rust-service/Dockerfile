# Service image: Rust binary on distroless (no shell, non-root). Standard: docs/rust.md in PioxolotlCori/standards.
# BINARY_FROM=source (default, local builds) compiles inside the image. CI compiles the binary in its own step and
# passes BINARY_FROM=prebuilt, so the image only copies dist/ (Kaniko skips the unused rust stage).
ARG BINARY_FROM=source

FROM docker.io/library/rust:1.100.1-trixie@sha256:a3425cc9e3be1e8aca3742fa9d3e149779c8c53f444da067f6747d5d0d6af882 AS source
# cargo-auditable embeds the dependency list in the binary, so trivy sees the Rust crates in the finished image (SBOM).
ARG AUDITABLE_VERSION=v0.7.8
ARG AUDITABLE_SHA256=6de0005fc0d414551da45d679bca258565d521ff8ee51c9da10ceed6b957a033
RUN curl -fsSL -o /tmp/auditable.tar.xz \
      "https://github.com/rust-secure-code/cargo-auditable/releases/download/${AUDITABLE_VERSION}/cargo-auditable-x86_64-unknown-linux-musl.tar.xz" \
 && echo "${AUDITABLE_SHA256}  /tmp/auditable.tar.xz" | sha256sum -c - \
 && tar -xJf /tmp/auditable.tar.xz -C /usr/local/cargo/bin --strip-components=1 \
      cargo-auditable-x86_64-unknown-linux-musl/cargo-auditable
WORKDIR /src
COPY . .
RUN cargo auditable build --release --locked && cp target/release/cori-service-template /service

FROM scratch AS prebuilt
COPY --chmod=0755 dist/cori-service-template /service

FROM ${BINARY_FROM} AS binary

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
ARG REVISION=unknown
LABEL org.opencontainers.image.source="https://github.com/PioxolotlCori/service-template" \
      org.opencontainers.image.revision="$REVISION"
COPY --from=binary /service /usr/local/bin/cori-service-template
ENV CORI_HEARTBEAT=/tmp/cori-heartbeat
USER nonroot
HEALTHCHECK --interval=60s --timeout=5s --start-period=30s CMD ["/usr/local/bin/cori-service-template", "health"]
ENTRYPOINT ["/usr/local/bin/cori-service-template"]
