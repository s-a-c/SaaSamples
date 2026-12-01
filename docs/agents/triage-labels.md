---
type: reference
title: Triage Labels
description: Mapping from the five canonical triage roles to the label strings used in Linear for the SaaSamples repo.
tags: [saasamples, agents, triage]
timestamp: 2026-12-01
provenance: agent
status: stable
---

# Triage Labels

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. 🏷 Label mapping](#1--label-mapping)
- [2. 🔧 Usage](#2--usage)

</details>

---

The skills speak in terms of five canonical triage roles. This file maps those roles to the label strings used in this repo's issue tracker.

## 1. 🏷 Label mapping

| Label in mattpocock/skills | Label in our tracker | Meaning |
| --- | --- | --- |
| `needs-triage` | `needs-triage` | Maintainer needs to evaluate this issue |
| `needs-info` | `needs-info` | Waiting on reporter for more information |
| `ready-for-agent` | `ready-for-agent` | Fully specified, ready for an AFK agent |
| `ready-for-human` | `ready-for-human` | Requires human implementation |
| `wontfix` | `wontfix` | Will not be actioned |

All five exist as labels on Linear team `S-a-c`, so the `triage` skill applies existing labels and creates nothing.

## 2. 🔧 Usage

When a skill mentions a role, for example "apply the AFK-ready triage label", use the corresponding label string from this table.

Edit the right-hand column to match whatever vocabulary you actually use.
