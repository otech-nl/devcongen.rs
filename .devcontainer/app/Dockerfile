ARG DEBIAN_VERSION=latest

FROM debian:${DEBIAN_VERSION}

WORKDIR /workspace

RUN apt-get update && apt-get upgrade -y
RUN apt-get install -y build-essential curl git unzip vim wget


ARG UID=1000
ARG GID=1000
ARG UNAME=devuser

RUN echo root:nimda | chpasswd
RUN groupadd -g $GID -o $UNAME && \
useradd -m -u $UID -g $GID -o -s /bin/bash $UNAME

USER $UNAME

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
# ENV PATH="/home/${UNAME}/.cargo/bin:${PATH}"
RUN . "$HOME/.cargo/env"
