FROM rust:1 as builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    gettext \
    postgresql-client \
    libpq-dev \
    git \
    curl \
    gcc \
    make \
    openssl \
    libssl-dev \
    clang

WORKDIR /scratch
COPY script/wasm-deps.sh .
RUN chmod a+x ./wasm-deps.sh && sleep 1 && ./wasm-deps.sh

WORKDIR /app

COPY . .
RUN cargo install wasm-pack
RUN chmod a+x ./script/presence-front.sh && sleep 1 && ./script/presence-front.sh
RUN cargo install --path ./ --force --no-default-features --features postgres
RUN cargo install --path presence-cli --force --no-default-features --features postgres
RUN cargo clean

FROM debian:stable-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libpq5 \
    libssl1.1

WORKDIR /app

COPY --from=builder /app /app
COPY --from=builder /usr/local/cargo/bin/prs /bin/
COPY --from=builder /usr/local/cargo/bin/presence /bin/

CMD ["presence"]

EXPOSE 7878
