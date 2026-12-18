FROM rust:alpine AS builder

WORKDIR /usr/src/seneschal
COPY . . 

RUN cargo install --path .

FROM alpine
COPY --from=builder /usr/local/cargo/bin/seneschal /usr/local/bin/seneschal
CMD ["seneschal"]

