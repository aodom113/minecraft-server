FROM rust:1.91-alpine3.22

RUN apk update && apk add --no-cache musl-dev git

RUN rustup component add rustfmt

RUN mkdir -p /root/.vscode-server/ && \
    chmod 777 /root && \
    chmod -R 777 /root/.vscode-server/
