"""The Fewer side of the SkillsBench test: Harbor's own Claude Code agent (the same install of
Claude Code at the same version, the same command line, flags and environment, byte for byte),
with Fewer installed as a person installs it from the build under test (install-fewer.sh) before
the run, the task's skills (when the trial has them) checked to be in Claude Code's folder as on
the plain side before Claude Code starts (skills-check.sh), and Fewer's own small files kept in the
trial's folder after it (agent/fewer/). On an arm's side (run.sh fewer+NAME: the tree holds
arm.conf), the arm's lines are then added to Fewer's config, after `fewer install --yes` (the
plugin reads its keys as each session starts), and checked before Claude Code starts
(arm-check.sh): a failing check fails the setup, and its verdict is kept (agent/arm-check.txt).
Loaded by run.sh with `--agent fewer_agent:FewerClaudeCode` (its folder on PYTHONPATH); the tree
it uploads is the folder SKB_FEWER_SRC names (run.sh makes it)."""

import os
import shlex

from harbor.agents.installed.claude_code import ClaudeCode

# where the tree goes in the container
TREE = "/opt/fewer-src"
# Fewer's store's files kept after the run (none bigger than 1 MB: its archives stay out)
KEEP = (
    "mkdir -p {out}; fewer --version >{out}/version.txt 2>&1; "
    'for f in "${{FEWER_HOME:-$HOME/.fewer}}"/*; do '
    '[ -f "$f" ] && [ "$(wc -c <"$f")" -le 1048576 ] && cp "$f" {out}/; done; true'
)
# an arm's lines at the end of Fewer's config (on a line of their own), then their check
ARM = (
    'c="${{FEWER_HOME:-$HOME/.fewer}}/config"; mkdir -p "${{c%/*}}" && '
    '{{ if [ -s "$c" ] && [ -n "$(tail -c 1 "$c")" ]; then echo; fi; cat {tree}/arm.conf; }} >>"$c" && '
    "sh {tree}/arm-check.sh {tree}/arm.conf {out}"
)


class FewerClaudeCode(ClaudeCode):
    @staticmethod
    def name() -> str:
        return "claude-code-fewer"

    async def install(self, environment) -> None:
        await super().install(environment)
        src = os.environ.get("SKB_FEWER_SRC", "")
        if not os.path.isfile(os.path.join(src, "install-fewer.sh")):
            raise RuntimeError("SKB_FEWER_SRC must name the folder run.sh makes (Fewer's programs, its plugin, install-fewer.sh)")
        await environment.upload_dir(src, TREE)
        await self.exec_as_root(
            environment,
            command=f"chmod -R a+rX {TREE} && cp {TREE}/bin/fewer {TREE}/bin/fewer-pack /usr/local/bin/ && chmod 755 /usr/local/bin/fewer /usr/local/bin/fewer-pack",
        )
        sessions = shlex.quote((self.environment_logs_dir / "sessions").as_posix())
        await self.exec_as_agent(
            environment,
            command=f'export PATH="$HOME/.local/bin:$PATH"; mkdir -p {sessions} && sh {TREE}/install-fewer.sh {TREE}',
            env={"CLAUDE_CONFIG_DIR": (self.environment_logs_dir / "sessions").as_posix()},
        )
        if os.path.isfile(os.path.join(src, "arm.conf")):
            out = shlex.quote((self.environment_logs_dir / "arm-check.txt").as_posix())
            await self.exec_as_agent(
                environment,
                command=ARM.format(tree=TREE, out=out),
                env={"CLAUDE_CONFIG_DIR": (self.environment_logs_dir / "sessions").as_posix()},
            )

    def _build_register_skills_command(self):
        """Harbor's own copy of the task's skills into Claude Code's folder, as on the plain side
        (none when the trial has no skills), then the check that the folder is the plain side's
        after Fewer's install (skills-check.sh): a failing check fails the setup, before Claude
        Code starts, and its verdict is kept in the trial's folder (agent/skills-check.txt)."""
        copy = super()._build_register_skills_command()
        if not copy:
            return copy
        out = shlex.quote((self.environment_logs_dir / "skills-check.txt").as_posix())
        return f"{copy} && sh {TREE}/skills-check.sh {shlex.quote(self.skills_dir)} {out}"

    async def run(self, instruction, environment, context) -> None:
        try:
            await super().run(instruction, environment, context)
        finally:
            out = shlex.quote((self.environment_logs_dir / "fewer").as_posix())
            try:
                await self.exec_as_agent(environment, command=KEEP.format(out=out))
            except Exception:
                pass
