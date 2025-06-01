ARG DEBIAN_VERSION=latest

FROM debian:${DEBIAN_VERSION}

WORKDIR /workspace

RUN apt-get update && apt-get upgrade -y
RUN apt-get install -y build-essential curl git unzip vim wget
RUN apt-get install -y python3-pip
