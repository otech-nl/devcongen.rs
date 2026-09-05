FROM rust:alpine

WORKDIR /devcongen

RUN apk update --no-cache && apk upgrade --no-cache
RUN apk add --no-cache bash build-base curl git sudo unzip vim wget

ARG UID=1000
ARG GID=1000
ARG UNAME=devuser

RUN echo root:nimda | chpasswd
RUN addgroup -g $GID $UNAME && \
    adduser -D -u $UID -G $UNAME -s /bin/bash $UNAME && \
    echo "$UNAME ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers

USER $UNAME

RUN curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
RUN cargo binstall --no-confirm bacon
RUN rustup component add rustfmt clippy-preview