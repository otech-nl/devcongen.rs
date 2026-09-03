ARG ALPINE_VERSION=latest

FROM alpine:${ALPINE_VERSION}

WORKDIR /devcongen

RUN apk add --no-cache bash build-base curl git unzip vim wget


ARG UID=1000
ARG GID=1000
ARG UNAME=devuser

RUN echo root:nimda | chpasswd && \
	addgroup -g $GID $UNAME && \
	adduser -D -u $UID -G $UNAME -s /bin/bash $UNAME

USER $UNAME

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/home/${UNAME}/.cargo/bin:${PATH}"

RUN curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
RUN cargo binstall --no-confirm bacon