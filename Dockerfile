# syntax=docker/dockerfile:1

# Local build: docker build --build-arg RUST_VERSION="$(python3 scripts/rust-version.py)" .
ARG RUST_VERSION
FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-alpine AS chef
RUN cargo install --locked --version 0.1.78 cargo-chef
WORKDIR /src

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
ARG TARGETARCH
# The musl target matching the build host is preinstalled in this image, so a
# same-arch build links natively. For the other arch the target is added and,
# since the dependency tree is pure Rust, linked statically with the bundled
# rust-lld, so no C cross-toolchain is required. The override must not apply
# to the host target, or proc-macro crates fail to link.
RUN case "$TARGETARCH" in \
        amd64) target=x86_64-unknown-linux-musl ;; \
        arm64) target=aarch64-unknown-linux-musl ;; \
        *) echo "unsupported TARGETARCH: $TARGETARCH" >&2; exit 1 ;; \
    esac \
    && echo "$target" > /rust-target \
    && rustup target add "$target" \
    && if [ "$target" != "$(rustc -vV | sed -n 's/^host: //p')" ]; then \
        printf '[target.%s]\nlinker = "rust-lld"\n' "$target" > "$CARGO_HOME/config.toml"; \
    fi

COPY --from=planner /src/recipe.json ./
RUN cargo chef cook --release --locked --target "$(cat /rust-target)" --recipe-path recipe.json

COPY . .
RUN target="$(cat /rust-target)" \
    && cargo build --release --locked --target "$target" \
    && cp "target/$target/release/microdocodon" /microdocodon

FROM gcr.io/distroless/static-debian13:nonroot
COPY --from=builder /microdocodon /microdocodon
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/microdocodon"]
