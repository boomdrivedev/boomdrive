# AGENTS.md

The instructions for agents working in this repository are `CLAUDE.md`.
The rules and decisions every change keeps are claims in Boom:
`boom query --repository boomdrive` gives them, and
`boom query --path boomdrive:<file>` gives the claims that bind a file.
Read both before changing anything. A new rule or decision that guides
other work in its scope (the whole system, a context or this repository)
is proposed to Boom as a claim, and never written as a file; what one
change builds stays in its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
