RUN wget -qO- https://astral.sh/uv/install.sh | sh
RUN /root/.local/bin/uv init || true
RUN /root/.local/bin/uv python install
RUN /root/.local/bin/uv sync
