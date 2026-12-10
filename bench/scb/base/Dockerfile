# The base image of both sides: the harness's own environment image, plus Fewer's programs, its
# plugin, the claude-fewer starter and the name of the setup that starter runs (run.sh writes
# fewer-setup). Only the Fewer side starts any of it, and the plugin only where its setup loads it
# (every setup but cli).
FROM ghcr.io/astral-sh/uv:python3.12-trixie-slim
COPY fewer fewer-pack claude-fewer /usr/local/bin/
COPY fewer-plugin /opt/fewer-plugin
COPY fewer-setup /opt/fewer-setup
RUN chmod 755 /usr/local/bin/fewer /usr/local/bin/fewer-pack /usr/local/bin/claude-fewer && chmod 644 /opt/fewer-setup
