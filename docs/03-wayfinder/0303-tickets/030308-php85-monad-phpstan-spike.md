---
type: plan
title: T4 — PHP 8.5 Pipe (`|>`) + PHPStan Max Monad Spike
description: Wayfinder prototype ticket S-338. Prove the 8 monads and EntitledLease hold PHPStan level max inference across the PHP 8.5 pipe operator.
tags: [wayfinder, saasamples, phpstan, php]
timestamp: 2026-12-01
provenance: agent
status: draft
related: [docs/0302, docs/030302, docs/030304, docs/0502]
---
# T4 — PHP 8.5 Pipe (`|>`) + PHPStan Max Monad Spike

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)

</details>

---
- **Type:** `wayfinder:prototype` (HITL)
- **Status:** Open · Unclaimed
- **Linear:** [S-338](https://linear.app/s-a-c/issue/S-338). Linear is the source of truth. This file is a local copy.
- **Blocked by:** none. Both former blockers, T1 and T2, are Done.
- **In the design:** Stage 8, `kernel/tests/Fp/TypeInferenceTest.php`.

## 1. ❓ Question

Do the 8 monads plus `EntitledLease<TApp>` hold PHPStan `level: max` generic inference across the PHP 8.5 pipe operator (`|>`) without `@phpstan-ignore` lines or collapses to `mixed`?

## 2. ✅ Resolution

None yet.
