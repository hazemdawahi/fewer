# The base image of both sides: the harness's own environment image, plus Fewer's programs and the
# claude-fewer starter (only the Fewer side starts it).
FROM ghcr.io/astral-sh/uv:python3.12-trixie-slim
COPY fewer fewer-pack claude-fewer claude-fewer-minimal skills-name-only /usr/local/bin/
RUN chmod 755 /usr/local/bin/fewer /usr/local/bin/fewer-pack /usr/local/bin/claude-fewer /usr/local/bin/claude-fewer-minimal /usr/local/bin/skills-name-only
