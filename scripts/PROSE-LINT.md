# Prose lint exceptions

This repo runs the home workspace prose linter on its documentation:

    python3 -I ~/.config/agents/skills/asd-ste100/scripts/ste-lint.py --disable semicolon <files>

## Why `--disable semicolon`

The home documentation tool (`~/scripts/documentation-structure`) inserts a
table-of-contents block into every file it normalises. That block opens with
a `<summary style="...">` line carrying four CSS semicolons. The prose linter
reads the line as prose and fails the file on all four. Every document with a
table of contents is affected, in this repo and in the others on this machine.
The semicolons are CSS, not prose, so the rule is disabled for the run. A
prose semicolon would be hidden by this, so a prose semicolon has to be
caught in review.

## Links

The home checker (`~/scripts/documentation-structure check docs`) is the
authority on links and anchors. Since 2026-12-01 it link-checks every
committed file under `docs/`, including the legacy-override folders such
as `docs/agents/`, which it used to skip.

`scripts/check_doc_links.py` is kept for one reason: it reads the working
tree, so it also covers files that are not yet committed. Its anchor rule
is approximate and it has raised false alarms. When it and the home
checker disagree, the home checker is right.

## Accepted findings

After the prose pass of 2026-12-01, six hard findings remain. Each is a
`synonym-rotation` finding where both words are correct where they stand.

| Where | Word | Why it stays |
| --- | --- | --- |
| Both design copies, the `File` table header | `modify` | The column says whether a file is created or modified. It is a fixed label repeated in every stage. |
| Both design copies, the ledger entry row | `delete` | "There is no update or delete path" names the database operations. `remove` would be less exact. |
| Both design copies, the `split_cache_tables` migration row | `Alters` | The migration runs `ALTER TABLE`. |

The two design copies are `docs/05-designs/0502-saasamples.md` and
`build/egm_artefacts/design_draft.md`. They carry the same text, so a finding
in one is a finding in the other.

## What is not fixed

Passive voice is advisory, not hard. About 270 findings remain, most of them
in the Given/When/Then acceptance criteria, where passive voice is the right
register. They were left alone by decision.

The brainstorm brief and the divergent exploration under
`build/egm_artefacts/` are historical records. They were not edited.
