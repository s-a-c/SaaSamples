---
type: reference
title: T2 — Pin Laravel, Filament, Livewire & Herd Versions
description: Wayfinder ticket S-336, closed. Verified Composer version pins for Laravel 13, Filament 5, Livewire 4, PHPStan, and Pest on Herd PHP 8.5, plus local Herd service ports.
tags: [wayfinder, saasamples, laravel, filament, herd]
timestamp: 2026-12-02
provenance: agent
status: stable
related: [docs/0302, docs/0502]
---
# T2 — Pin Laravel, Filament, Livewire & Herd Versions

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)
  - [2.1. 🔌 Local Herd Services & Ports](#21--local-herd-services--ports)
  - [2.2. 📌 Verified Composer Pins (`php: ^8.5`)](#22--verified-composer-pins-php-85)
  - [2.3. ⚠ Caveats](#23--caveats)
  - [2.4. 🔗 Sources](#24--sources)

</details>

---
- **Type:** `wayfinder:research` (AFK)
- **Status:** Closed (`2026-12-01`)
- **Blocked by:** None
- **Superseded in part:** the Composer pins and the PostgreSQL port were replaced on 2026-12-02 by the Laravel Rust re-platform. The Reverb and RustFS rows still hold. See section 3.3 of the [map](../0302-saasamples-map.md).

## 1. ❓ Question

Which exact, installable Laravel, Filament, Livewire, PHPStan, and Pest versions are compatible with Herd PHP 8.5 and PostgreSQL 18? Where do the local Herd services listen?

## 2. ✅ Resolution

Verified `2026-12-01` against local Herd binaries/configs (read-only) and Packagist v2 metadata.

### 2.1. 🔌 Local Herd Services & Ports
- **Herd PHP:** `8.5.13` (`/Users/s-a-c/Library/Application Support/Herd/bin/php85`), Composer `2.11.2`, Herd `2.2.1`. All required extensions verified loaded (`pdo_pgsql`, `pgsql`, `bcmath`, `intl`, `mbstring`, `sodium`, `openssl`, `gd`, `imagick`, `zip`, `pcntl`, `sockets`, `xdebug`).
- **Herd PostgreSQL `18.0`:** **`127.0.0.1:5437`** (port `5432` is Homebrew PostgreSQL `18.7`). Set `DB_PORT=5437` to target Herd PostgreSQL 18.0.
- **Herd Reverb `1.x`:** **`127.0.0.1:8383`** (launched with `--port=8383`, overriding `.env`'s `8080`). HTTPS/WSS proxy at `https://reverb.herd.test` (dashboard `https://reverb-dashboard.herd.test`).
- **Herd RustFS `1.0.0.89` (S3):** API `http://127.0.0.1:9000`, Console `http://127.0.0.1:9001`, HTTPS proxy `https://rustfs.herd.test`. Use `AWS_USE_PATH_STYLE_ENDPOINT=true`.
- **Herd Mail:** SMTP `127.0.0.1:2525`.

### 2.2. 📌 Verified Composer Pins (`php: ^8.5`)
- `laravel/framework`: `^13.44` (`v13.44.1`)
- `filament/filament`: `^5.12` (`v5.12.3`) — requires `livewire/livewire: ^4.4.9` and Tailwind CSS v4.1+ (`Filament\Schemas\*` unified schema API)
- `livewire/livewire`: `^4.4.9` (`v4.4.10`)
- `laravel/reverb`: `^1.14` (`v1.14.0`)
- `league/flysystem-aws-s3-v3`: `^3.35` (`3.35.3`)
- `phpstan/phpstan`: `^2.3.5` (`2.3.7`) + `larastan/larastan`: `^3.15` (`v3.15.0`)
- `pestphp/pest`: `^5.3` (`v5.3.7`) + `pestphp/pest-plugin-laravel`: `^5.0` (`v5.0.1`) + `pestphp/pest-plugin-livewire`: `^5.0` (`v5.0.0`)

### 2.3. ⚠ Caveats
- **Pest 5 + PHPUnit upper conflict:** `pestphp/pest v5.3.7` conflicts with `phpunit/phpunit >13.4.7`, while `laravel/laravel` defaults to `phpunit/phpunit: ^12.5.12`. Remove `phpunit/phpunit` from root `require-dev` before installing Pest 5 so Composer resolves `phpunit/phpunit 13.4.7` cleanly.
- **Symfony 8 compatibility:** Pest 5 pulls `symfony/process ^8.1.10` (`php >= 8.4.1`). All pinned Laravel 13, Filament 5, Livewire 4, and Reverb packages declare Symfony 8 compatibility.

### 2.4. 🔗 Sources
- Packagist v2 API (`laravel/framework`, `filament/filament`, `filament/support`, `livewire/livewire`, `laravel/reverb`, `league/flysystem-aws-s3-v3`, `phpstan/phpstan`, `larastan/larastan`, `pestphp/pest`, `pestphp/pest-plugin-laravel`, `pestphp/pest-plugin-livewire`)
- [Filament v5 Upgrade Guide](https://filamentphp.com/docs/5.x/upgrade-guide)
- [Pest Upgrade Guide](https://pestphp.com/docs/upgrade-guide)
