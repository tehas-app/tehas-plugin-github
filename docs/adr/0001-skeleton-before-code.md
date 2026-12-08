---
status: accepted
date: 2026-12-04
---

# The skeleton before the code

Kind: explanation

## Context and Problem Statement

The GitHub adapter becomes a plugin (tehas-factory#3321). Its code lives
in tehas-factory's `console/github`, and the work that splits it into a
pure core and one shell happens there, through several pull requests,
before it can run as a component. This repository must be ready to take
the code: held to tehas-standard v3, with its pointer, its architecture
test and its manifest. Where does the code live meanwhile?

## Considered Options

- The skeleton here now; the code stays in the factory and moves here in
  one step (tehas-factory#3326).
- Copy the code here now and keep both copies in step until the move.

## Decision Outcome

Chosen option: the skeleton here now, the code moved in one step,
because a copy in both places would put every piece of GitHub knowledge
in two modules (coding standard R1) for the whole time the split takes.

### Consequences

- Good, because the repository's gate (the architecture test, the
  manifest against the host's schema, the workflows) is green before the
  first line of code arrives, so the move is checked from its first
  commit.
- Bad, because until the move the `plugin` job builds nothing and the
  R11 to R14 checks count only a placeholder; `docs/architecture.md`
  section 8 lists each such departure until #3326.
