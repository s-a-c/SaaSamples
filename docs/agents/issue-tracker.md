---
type: reference
title: Issue Tracker: Linear
description: Where issues live for the SaaSamples repo and how the engineering skills read and write them. Linear project P-S-9 on team S-a-c, through the Linear MCP tools.
tags: [saasamples, agents, linear]
timestamp: 2026-12-01
provenance: agent
status: stable
---

# Issue Tracker: Linear

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🧭 Workflow conventions](#1--workflow-conventions)
- [2. 🔧 Operations](#2--operations)
- [3. 🚨 Pitfalls](#3--pitfalls)

</details>

---

Issues for this repo live in the Linear project **SaaSamples** (`P-S-9`), team **S-a-c** (key `S`), workspace `s-a-c`: https://linear.app/s-a-c/project/saasamples-7598587afb40

Use the Linear MCP tools (`save_issue`, `list_issues`, `get_issue`, `save_comment`, `sub_issues_write`). Not `gh`, and not markdown files. Always pass `team: "S-a-c"` when you create an issue. Pass `project: "P-S-9"` as well, so nothing lands outside the project.

## 1. 🧭 Workflow conventions

- **Wayfinder**: the map is one issue labelled `wayfinder:map`, holding the Destination, Notes, Decisions so far, Not yet specified, and Out of scope sections. Its tickets are child issues (`parentId` set to the map) labelled `wayfinder:<research|prototype|grilling|task>`. Blocking uses the native `blockedBy` relation. One ticket per session. Claim by assigning first. Resolve by resolution comment, then close, then append the gist to the map's Decisions so far.
- **Triage**: the five canonical labels exist as labels on team `S-a-c`. See `triage-labels.md`.
- **Glossary**: use the terms in `CONTEXT.md` at the repo root in issue titles and bodies. See `domain.md`.

## 2. 🔧 Operations

- **Create an issue**: `save_issue` with `title`, `description`, `team`, and `project`. Add `labels` and `parentId` where they apply.
- **Read an issue**: `get_issue` with the identifier, for example `S-334`. Pass `includeRelations: true` to see blockers.
- **List issues**: `list_issues` filtered by `project` or `team`.
- **Comment**: `save_comment` with `issueId` and `body`.
- **Apply or remove labels**: `save_issue` with `addLabels` or `removeLabels`.
- **Change state**: `save_issue` with `state`, for example `In Progress` or `Done`.
- **Close with a resolution**: `save_comment`, then `save_issue` with `state: "Done"`.
- **Attach or detach a child ticket**: `sub_issues_write`. So far `parentId` attached every ticket at creation. Use this tool to re-parent an existing issue, or to remove one from a map.

## 3. 🚨 Pitfalls

- **Never guess an issue identifier.** Create the child first, then link it. An invented `S-nnn` can name an unrelated real issue, and Linear will attach it as a relation.
- **Read back the body after a patch.** `save_issue` with `patch` matches on exact text. A partial match splits a line silently. Prefer a full `description` when more than one scattered line changes.
- **The map is an index.** Gist each decision on the map and link its ticket. Do not restate a ticket's detail there.
