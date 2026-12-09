# tlor-server + the web build in one image. The runtime image needs a full
# Rust toolchain: the server compiles player code with rustc.
#
#   docker build -t tlor .
#   docker run --rm -p 8787:8787 \
#     --read-only --tmpfs /tmp:rw,exec,size=512m \
#     --memory 1g --pids-limit 256 --cpus 2 \
#     --cap-drop ALL --security-opt no-new-privileges tlor
#
# Then open http://localhost:8787. See docs/WEB.md (especially "Security").

FROM rust:1-slim AS build
RUN rustup target add wasm32-unknown-unknown
WORKDIR /src
COPY . .
RUN cargo build --release -p tlor_server && ./scripts/build-web.sh /src/dist

FROM rust:1-slim
RUN useradd --create-home --shell /usr/sbin/nologin player
COPY --from=build /src/target/release/tlor-server /usr/local/bin/tlor-server
COPY --from=build /src/dist /srv/dist
USER player
ENV TMPDIR=/tmp
EXPOSE 8787
CMD ["tlor-server", "--addr", "0.0.0.0:8787", "--web", "/srv/dist"]
