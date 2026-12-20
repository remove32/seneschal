FROM rust:alpine AS builder
LABEL org.opencontainers.image.source = "https://github.com/remove32/seneschal"

WORKDIR /usr/src/seneschal
COPY . . 

RUN cargo install --path .

FROM alpine
COPY --from=builder /usr/local/cargo/bin/seneschal /usr/local/bin/seneschal
CMD ["seneschal"]

