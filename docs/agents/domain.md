---
type: playbook
title: Domain Docs
description: How the engineering skills consume the SaaSamples repo's domain documentation, the glossary and the decision records, before exploring the codebase.
tags: [saasamples, agents, domain]
timestamp: 2026-12-01
provenance: agent
status: stable
---

# Domain Docs

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Before exploring, read these](#1--before-exploring-read-these)
- [2. 📁 File structure](#2--file-structure)
- [3. 💬 Use the glossary's vocabulary](#3--use-the-glossarys-vocabulary)
- [4. 🔀 Flag decision conflicts](#4--flag-decision-conflicts)

</details>

---

How the engineering skills should consume this repo's domain documentation when exploring the codebase. This repo is single-context.

## 1. 🧭 Before exploring, read these

- `CONTEXT.md` at the repo root. It is the glossary.
- `docs/06-adr/`: the decision records that touch the area you are about to work in. None exist yet.

If any of these don't exist, **proceed silently**. Don't flag their absence. Don't suggest creating them upfront. The `domain-modeling` skill, reached via `grill-with-docs` and `improve-codebase-architecture`, creates them lazily when terms or decisions actually get resolved.

## 2. 📁 File structure

Single-context repo:

```text
/
├── CONTEXT.md
├── docs/
│   └── 06-adr/          ← decision records
└── (source)
```

The `06-adr/` folder carries a numeric prefix because this repo follows the home workspace documentation rules. Under those rules a documentation folder needs two things once it holds content: a contents page at `0601-contents.md` and a semantic index at `0698-index.md`. Create both with the first decision record. File names inside the folder follow the same prefix rule. A record is `0602-<slug>.md`, `0604-<slug>.md`, and so on. Use tails that are neither multiples of 3 or 5 nor the reserved `01` and `98`.

The design document's Future Improvements and the Wayfinder map's Not yet specified both call for decision records for the hard-to-reverse architectural decisions. Those are the first candidates.

## 3. 💬 Use the glossary's vocabulary

When your output names a domain concept (in an issue title, a refactor proposal, a hypothesis, a test name), use the term as defined in `CONTEXT.md`. Don't drift to synonyms the glossary explicitly avoids.

If the concept you need isn't in the glossary yet, treat that as a signal. Either you are inventing language the project does not use, so reconsider. Or there is a real gap, so note it for `domain-modeling`.

## 4. 🔀 Flag decision conflicts

If your output contradicts an existing decision record, surface it explicitly rather than silently overriding:

> _Contradicts the schema-per-context decision, but worth reopening because…_
