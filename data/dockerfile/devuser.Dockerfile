WORKDIR /{{name}}

ARG UID=1000
ARG GID=1000
ARG UNAME=devuser

RUN echo root:nimda | chpasswd
RUN addgroup -g $GID $UNAME && \
    adduser -D -u $UID -G $UNAME -s /bin/bash $UNAME && \
    echo "$UNAME ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers

USER $UNAME
