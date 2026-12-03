---
type: plan
title: T4 — PHP 8.5 Pipe (`|>`) + PHPStan Max Monad Spike
description: Wayfinder prototype ticket S-338, cancelled without running on 2026-12-02. It would have proven the 8 monads under static analysis on PHP 8.5. The Laravel Rust re-platform superseded it.
tags: [wayfinder, saasamples, phpstan, php]
timestamp: 2026-12-02
provenance: agent
status: deprecated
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
- **Status:** Canceled on 2026-12-02 · Superseded · Never run
- **Linear:** [S-338](https://linear.app/s-a-c/issue/S-338). Linear is the source of truth. This file is a local copy.
- **Blocked by:** none. Both former blockers, T1 and T2, are Done.
- **In the design:** nothing. The Laravel Rust design has no inference test. Two `compile_fail` doctests in its Stage 7 prove the sealed `EntitledLease<TApp>` instead.

## 1. ❓ Question

Do the 8 monads plus `EntitledLease<TApp>` hold PHPStan `level: max` generic inference across the PHP 8.5 pipe operator (`|>`) without `@phpstan-ignore` lines or collapses to `mixed`?

## 2. ✅ Resolution

Cancelled on 2026-12-02 without running. The platform moved from Laravel 13 on PHP 8.5 to Laravel Rust, and the question no longer applies. Rust's `Option` and `Result` are native, so there is no pipe operator and no static-analysis inference to test. The sealed `EntitledLease<TApp>` that replaced the spike is proven by two `compile_fail` doctests in Stage 7 of the design, and needs no spike. See section 3.3 of the [map](../0302-saasamples-map.md).
