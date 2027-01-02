# The engine on its own, for scripts and CI: index, search, find errors and audit.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY engine engine
COPY plugins plugins
COPY skills skills
COPY knowledge knowledge
RUN cargo build --release --locked --manifest-path engine/Cargo.toml

FROM debian:bookworm-slim
RUN useradd --create-home --uid 10001 fenvyr
COPY --from=build /src/engine/target/release/fenvyr-engine /usr/local/bin/
USER fenvyr
WORKDIR /work
ENTRYPOINT ["fenvyr-engine"]
