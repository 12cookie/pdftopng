FROM rust:1 AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

COPY src ./src

RUN cargo build --release

FROM ubuntu:noble

WORKDIR /tmp
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    wget \
    coreutils \
    && ARCH=$(uname -m) \
    && if [ "$ARCH" = "aarch64" ]; then PDFIUM_ARCH="arm64"; else PDFIUM_ARCH="x64"; fi \
    && wget -q "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7834/pdfium-linux-${PDFIUM_ARCH}.tgz" \
    && tar -xzf "pdfium-linux-${PDFIUM_ARCH}.tgz" \
    && cp lib/libpdfium.so /usr/lib/libpdfium.so \
    && chmod 755 /usr/lib/libpdfium.so \
    && rm -rf /tmp/* /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/pdftopng .

EXPOSE 3000

ENV BIND_ADDR=0.0.0.0:3000
ENV RUST_LOG=info
ENV LD_LIBRARY_PATH=/usr/lib:/usr/local/lib

CMD ["./pdftopng"]
