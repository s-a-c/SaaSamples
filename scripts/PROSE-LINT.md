# Prose lint exceptions

This repo runs the home workspace prose linter on its documentation:

    python3 -I ~/.config/agents/skills/asd-ste100/scripts/ste-lint.py <files>

The run disables no rule. The linter on this machine comes from
`s-a-c/asd-ste100-skill`, the fork that fixed how it reads the generated
table-of-contents line (PR #2, merged 2026-12-02). An install from upstream
(`danyuchn/asd-ste100-skill`) predates that fix. Its sign is four `semicolon`
findings on the `<summary style` line of every file with a table of contents.
Reinstall from the fork. Do not disable the rule instead: that hides a prose
semicolon as well.

## Links

The home checker (`~/scripts/documentation-structure check docs`) is the
authority on links and anchors. Since 2026-12-01 it link-checks every
committed file under `docs/`, including the legacy-override folders such as
`docs/agents/`, which it used to skip.

`scripts/check_doc_links.py` is kept for one reason: it reads the working
tree, so it also covers files that are not yet committed. Its anchor rule
is approximate and it has raised false alarms. When it and the home
checker disagree, the home checker is right.

## Accepted findings

None. After the re-platform of 2026-12-02, both design copies report zero
hard findings.

The prose pass of 2026-12-01 had left three words in each copy, each a
`synonym-rotation` finding where both words were right where they stood. The
rewrite words all three out. The implementation-plan table header now reads
`Kind`. The ledger row names its statement types inside code spans. The cache
migration row carries the `ALTER TABLE` statement in a code span.

The two design copies are `docs/05-designs/0502-saasamples.md` and
`build/egm_artefacts/design_draft.md`. They carry the same text, so a finding
in one is a finding in the other.

## What is not fixed

Passive voice is advisory, not hard. About 270 findings remain, most of them
in the Given/When/Then acceptance criteria, where passive voice is the right
register. They were left alone by decision.

The brainstorm brief and the divergent exploration of 2026-12-01 under
`build/egm_artefacts/` are historical records. They were not edited. The
exploration of 2026-12-02, `adhd_exploration_rust.md`, is new text and reports
none. A run
over every tracked Markdown file reports 33 hard findings in them. They are
27 `long-sentence`, 5 `synonym-rotation` and 1 `semicolon`, the last in
`concepts_brief.md` on line 102. Disabling the rule hid that semicolon.
