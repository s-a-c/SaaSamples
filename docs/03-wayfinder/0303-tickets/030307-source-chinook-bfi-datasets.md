---
type: research
title: T3 — Source BFI Industry Data & Chinook PG Schema
description: Wayfinder ticket S-337, closed. Exact table and NULL inventory for Chinook v1.4.5, and which BFI datasets exist, in what format, under what licence, and what BFI does not publish.
tags: [wayfinder, saasamples, chinook, bfi, data]
timestamp: 2026-12-01
provenance: agent
status: stable
related: [docs/0302, docs/0502]
---
# T3 — Source BFI Industry Data & Chinook PG Schema

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)
  - [2.1. 🎵 Chinook (`lerocha/chinook-database` v1.4.5, MIT License)](#21--chinook-lerochachinook-database-v145-mit-license)
  - [2.2. 🎬 BFI Industry Data (`bfi.org.uk/industry-data-insights`)](#22--bfi-industry-data-bfiorgukindustry-data-insights)
  - [2.3. 🔗 Sources](#23--sources)

</details>

---
- **Type:** `wayfinder:research` (AFK)
- **Status:** Closed (`2026-12-01`)
- **Blocked by:** None

## 1. ❓ Question

What are the exact schemas, nullable columns, formats, and licence terms of Chinook (`lerocha/chinook-database`) and BFI Industry Data?

## 2. ✅ Resolution

Verified `2026-12-01` from primary SQL/ODS files (local evidence in `/tmp/chinook-t3/` and `/tmp/bfi-t3/`).

### 2.1. 🎵 Chinook (`lerocha/chinook-database` v1.4.5, MIT License)
- **11 tables, 15,607 rows exact, 11 foreign keys:**
  - `album` (347 rows, 0 nullable)
  - `artist` (275 rows, `name` nullable in DDL, 0 NULLs in data)
  - `customer` (59 rows, NULLs in data: `company` 49/59, `fax` 47/59, `state` 29/59, `postal_code` 4/59, `phone` 1/59, `support_rep_id` 0/59)
  - `employee` (8 rows, NULLs in data: `reports_to` 1/8 root manager, rest 0)
  - `genre` (25 rows, 0 NULLs in data)
  - `invoice` (412 rows, NULLs in data: `billing_state` 202/412, `billing_postal_code` 28/412, rest 0)
  - `invoice_line` (2,240 rows, 0 nullable)
  - `media_type` (5 rows, 0 NULLs in data)
  - `playlist` (18 rows, 0 NULLs in data)
  - `playlist_track` (8,715 rows, composite PK `(playlist_id, track_id)` with no surrogate)
  - `track` (3,503 rows, NULLs in data: `composer` 977/3503. `album_id`, `genre_id`, `bytes` are nullable in DDL but have 0 NULLs in data)
- **Null-impossible 6NF implications:** Split optional attributes into fact tables (`track_composers` 2,526 rows, `employee_reporting_lines` 7 rows, `customer_companies` 10 rows, `customer_faxes`, `customer_postal_details`, `invoice_billing_regions`). Introduce our Dual-Key (`BIGINT` PK + `UUIDv7 uuid`) on `playlist_track` and every entity. Store `unit_price` / `total` as `BIGINT` minor units + currency code.

### 2.2. 🎬 BFI Industry Data (`bfi.org.uk/industry-data-insights`)
- **Seedable real datasets:**
  - **Weekend Box Office Figures (weekly, 2017–2026, `.ods` only):** Columns verified: `#`, `Rank`, `Film`, `Country of Origin`, `Weekend Gross`, `Distributor`, `% change on last week`, `Weeks on release`, `Number of cinemas`, `Site average`, `Total Gross to date`. Parser must skip title rows and occasional non-data rows (including the BFI's "Hello to Jason Isaacs" Easter egg row).
  - **Statistical Yearbook (annual, 17 chapter tables, `.ods` for 2024 edition / `.xlsx` for 2018–2023):** It holds annual and monthly UK admissions (1935–2023). It also holds the Top Films table (`Rank`, `Title`, `Country of origin`, `Box office gross`, `Widest point of release`, `Opening weekend gross`, `Distributor`), the UK qualifying and independent top-20 lists, genres, languages, and aggregate BBFC classification counts.
- **What BFI does NOT publish:**
  - **No bulk cast/director filmography:** BFI Filmography (`filmography.bfi.org.uk`) was taken offline in 2022. `collections-search.bfi.org.uk` is browse-only with no API or bulk export.
  - **No per-film BBFC certification dataset** (yearbook only holds aggregate counts).
  - **No CSV or API** (`.ods`, `.xlsx`, and official-statistics PDFs only).
- **Licence split:** BFI website `.ods` files sit under BFI's personal/non-commercial website terms ("reserve all rights", not OGL). Only `gov.uk`-published BFI official statistics pages carry Open Government Licence v3.0.
- **Phase 2 BFI schema plan:** Seed `films`, `distributors`, `releases`, `weekend_charts`, and `annual_admissions` from real BFI `.ods` tables for non-commercial local demos (attributed "Source: BFI / CAA / Comscore", never redistributed as open data). Source `people` / `film_credits` (Directors/Cast) either from CC0 Wikidata extracts or clearly labeled synthetic UK cinema fixtures.

### 2.3. 🔗 Sources
- [lerocha/chinook-database](https://github.com/lerocha/chinook-database)
- [BFI Industry Data and Insights](https://www.bfi.org.uk/industry-data-insights)
- [BFI Weekend Box Office Figures](https://www.bfi.org.uk/industry-data-insights/weekend-box-office-figures)
- [BFI Statistical Yearbook](https://www.bfi.org.uk/industry-data-insights/statistical-yearbook)
- [BFI Filmography Archive Notice](https://www.bfi.org.uk/bfi-national-archive/research-bfi-archive/bfi-filmography)
- [BFI Terms of Use](https://www.bfi.org.uk/terms-use)
- [BFI on gov.uk (OGL v3.0)](https://www.gov.uk/government/organisations/british-film-institute)
