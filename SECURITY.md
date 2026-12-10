# Security policy

## Reporting a problem

Please do not open a public issue for a security problem. Report it privately:

https://github.com/hazemdawahi/fewer/security/advisories/new

Say what you found, how to make it happen again, your system, and the output of `fewer --version`. Never paste a secret or a chat's words.

I aim to answer within a week. A fix goes out as a new release, and you are credited in its notes unless you would rather not be.

## Which versions get fixes

The newest release. Update with `fewer update`.

## What Fewer touches

Fewer runs on your computer: it has no server, no account and no telemetry, and what it saves stays in `~/.fewer`. Before it saves anything, it hides values that look like secrets: [the list of shapes](search/SECRETS.md).
