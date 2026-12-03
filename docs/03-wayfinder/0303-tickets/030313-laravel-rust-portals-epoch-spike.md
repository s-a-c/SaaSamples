---
type: plan
title: T6 — Laravel Rust Portals and Epoch Spike
description: Wayfinder ticket S-340, closed. Run on 2026-12-02. Five of eight portal and epoch claims hold, two hold with corrected wording, and the dialog claim holds in Safari and fails in Chrome 158. After the run the tenant site was secured, and three faults found there were corrected. On 2026-12-03 the Caddy overlay was applied, and the Reverb socket answers on port 443.
tags: [wayfinder, saasamples, laravel-rust, inertia, react]
timestamp: 2026-12-02
provenance: agent
status: stable
related: [docs/0302, docs/0502, docs/030311]
---
# T6 — Laravel Rust Portals and Epoch Spike

<!-- generated-toc -->
<details>
  <summary style="font-size: 1.25em; font-weight: bold; margin: 0.83em 0; cursor: pointer;">
    Expand for Table of Contents
  </summary>

- [1. ❓ Question](#1--question)
- [2. ✅ Resolution](#2--resolution)
- [3. 🔧 What the design takes from it](#3--what-the-design-takes-from-it)

</details>

---
- **Type:** `wayfinder:prototype` (HITL)
- **Status:** Done · Claimed and run 2026-12-02 · Closed 2026-12-03 after the Safari check
- **Linear:** [S-340](https://linear.app/s-a-c/issue/S-340). Linear is the source of truth. This file is a local copy.
- **Blocked by:** none.
- **In the design:** Stages 10 and 12, and the Technical Plan sections "Epoch binding", "The portal kit", and "Registration from a crate".

## 1. ❓ Question

Can the following be proven on Laravel Rust `0.1.4`, with the stack `~/Herd/myrustapp` ships, before Stages 10 and 12 of the design build on them?

1. A `409` response with a JSON body and no `X-Inertia-Location` reaches the React router `error` hook without a hard page reload. The form state of the open page is intact afterwards.
2. A reconnect endpoint returns a fresh signed `X-SaaSamples-Epoch` token. The page's next Inertia request succeeds with it, again without a reload.
3. An Application crate's routes reach the router. Either a crate's `ServiceProvider` can add routes itself, or `PortalContribution::routes(&mut Router)`, called from a registry loop in `apps/tenant`, is enough.
4. `createInertiaApp` resolves pages from several folders, so an Application crate can ship `resources/js/pages/<Name>/` inside the crate.
5. Two Herd sites, one per binary, each keep their one session guard. A cookie minted by one binary fails verification on the other.
6. A native `<dialog>` opened with `showModal()` stays open through repeated `Esc` presses when its `cancel` handler prevents the default, in Safari as well as Chrome.
7. Echo fires a reconnect event and a disconnect event after a Reverb restart, in the packages Stage 12 adds. Their names are recorded. A status call made from the reconnect returns the new epoch, so a push missed during the restart is caught.
8. `visibilitychange` to visible fires inside an Inertia page without a reload. A status call made from it finds drift that happened while the tab was hidden.

## 2. ✅ Resolution

Run on 2026-12-02 against `laravel-rust 0.1.4`, `@inertiajs/react` 3.11.0, `laravel-echo` 2.6.3, `pusher-js` 8.6.0, and Chrome 158. The spike sits on branch `spike/s-340`, under `spike-s340/`. It has two binaries, one Application crate, three pages, and no database. Herd serves it as `s340-tenant.test` and `s340-platform.test`. A spike-owned Reverb ran on `127.0.0.1:8384`, apart from Herd's.

Five claims hold, two of them with their wording corrected. Claim 6 holds in Safari and is disproved in Chrome 158.

| # | Claim | Verdict | Evidence |
| --- | --- | --- | --- |
| 1 | A `409` JSON body reaches the router `error` hook without a reload | Holds. The hook is `httpException`, not `error` | The `error` hook fired 0 times. The page kept its `bootId`. The typed note survived. Inertia's own dialog stayed away because the page cancelled the event |
| 2 | Reconnect returns a fresh token and the next request succeeds without a reload | Holds | The token moved to epoch 3. The next visit succeeded and the props followed. The page mounted once |
| 3 | An Application crate's routes reach the router | Holds | `ServiceProvider::register` calls `app.routing().web(...)`. The binary adds the provider with `with_providers`. `/demo/ping` answered from the crate |
| 4 | `createInertiaApp` resolves pages from several folders | Holds, under one condition | One hoisted `node_modules` must sit above the apps and the crates. Without it the build fails on `react/jsx-runtime` |
| 5 | Two Herd sites keep separate guards, and one's cookie fails on the other | Holds | Each site accepts its own session. Each treats the other's cookie value, offered under its own cookie name, as a guest. `302` to the login page, no error |
| 6 | A native `<dialog>` survives repeated `Esc` when `cancel` is prevented | Holds in Safari. Disproved in Chrome 158 | Chrome: two presses were survived. The third closed it, though `cancel` fired and was prevented. A click between presses changed nothing. Safari, 2026-12-02 and 2026-12-03: two, then nine `cancel` events prevented with no `close`. Reconnect closed it each time |
| 7 | Echo fires a reconnect and a disconnect event after a Reverb restart | Holds. The names differ from the claim | A restart raises `connecting_in`, then `state_change` from `connected` to `connecting`, then `connecting` to `unavailable`. It never raises `disconnected`. The reconnect is `state_change` from `unavailable` to `connected` |
| 8 | `visibilitychange` finds drift made while hidden | Holds for the handler. The real tab switch is a human check | The event ran a status call that found epoch 6 against the tab's 5, with no reload. The event was dispatched by hand, because the automation browser cannot hide a tab |

## 3. 🔧 What the design takes from it

1. **Claim 1.** The page listens for `router.on('httpException')` and cancels it. The `409` must carry no `X-Inertia` header either. With that header the client swaps the page out.
2. **Claim 4.** The workspace root holds a Bun workspace with `linker = "hoisted"` in `bunfig.toml`. Bun 1.4 installs isolated by default. The root view loads `resources/js/app.tsx` alone, and the resolver globs both roots.
3. **Claim 6.** `cancel` alone is not a guarantee. Chrome 158 closes the dialog on the third prevented `cancel`. The remedy was proven: reopen from the dialog's `close` event while the Entitlement is still closed. Safari needs no remedy. It kept the dialog open through nine prevented `cancel` events.
4. **Claim 7.** Bind to `pusher.connection.bind('state_change')`. `Echo.connector.onConnectionChange` reports Pusher's `unavailable` as `failed`, fires twice for `connected`, and never reports `reconnecting`.
5. **Two smaller facts.** Header names arrive lower-cased, so the middleware reads `x-saasamples-epoch`. Cargo 1.100.1 warns that the two `[lib] name = "app"` collide on `target/debug/libapp.rlib`. It is a warning today.

From the evening's faults the design takes three lines. Both binaries call `trust_proxies` for Herd's loopback proxy. No portal page calls a secure-context API before `herd secure`. A Reverb that serves `wss://` itself is started with `--hostname`. On this machine Caddy is the TLS edge, so Herd's own Reverb carries the socket, as the 2026-12-03 paragraphs below record.

The periodic poll fired on its own at 66 seconds and found a drift no push had delivered. That is the floor of R11 working.

After the run, on the evening of 2026-12-02, the tenant site was secured with Herd. Safari then logged `crypto.randomUUID is not a function` on `/app`, from a load made over plain `http://`. Three faults came to light, and all three are corrected in the spike:

1. **The error you saw.** The Editor page called `crypto.randomUUID` at module scope. That call exists only in a secure context, so the page threw while loading and never mounted. The id now comes from `crypto.getRandomValues`, which works on `http://` too.
2. **The guest redirect said `http://`.** The framework builds it from the request's origin and believes `X-Forwarded-Proto` only from a trusted proxy. Both binaries now call `trust_proxies(["127.0.0.1", "::1"])`, and the redirect reads `https://`.
3. **The socket failed.** The browser opened `wss://` and the spike's Reverb spoke plain `ws://`. Reverb now runs with `--hostname=s340-tenant.test`, which loads Herd's certificate for the site. `.env` sets `APP_URL` and `REVERB_SCHEME` to `https`.

On that secured site claim 7 was repeated over TLS with the same event names. A lost push was caught by the reconnect trigger 28 ms after the socket returned, and the periodic poll agreed 5 s later. One correction came with it. The first connect is also `connecting -> connected`. A `reconnect` trigger must wait for a second `connected`, or it fires at mount.

**Safari, 22:11 to 22:12 on 2026-12-02.** The author ran the page in Safari on the secured site. It mounted, and three reconnects each answered `200`. Two `cancel` events were prevented with no `close` between them. Reconnect then closed the dialog, and Safari logged `close` twice for that one close. Chrome logs it once. The socket did not connect in that run, because the build and the Reverb were being changed under it.

**Safari, 00:01 on 2026-12-03.** The author pressed `Esc` nine times on the open dialog. Nine `cancel` events were prevented with no `close`, and Reconnect closed it. So the claim holds in Safari. That page was still the one open since 22:12, so it carried the earlier build and logged no `esc keydown`. Herd restarted at 23:58, which reset the spike's in-memory epoch and made the open page read drift. The socket was re-checked at 00:28, below.

**Two corrections to the spike after that run.** The `bump` handler had answered `pushed: true` whatever happened, so it now answers the result of the publish. With Reverb down a bump reads `pushed: false`. The poll caught that drift at 50 s, and the socket returned at 95 s. The page now logs each `Esc` keydown beside the `cancel` event, so one log tells presses from events.

**Safari, 00:28 on 2026-12-03, after a reload.** On the current build Safari connected the socket over TLS 28 ms after mount, with no `reconnect` trigger at mount. It received the push 10 ms before the bump response, which read `pushed: true`. Safari does dispatch `esc keydown` beside each prevented `cancel`. Five, then three presses were prevented with no `close`. So the push path holds in Safari as well as Chrome.

One finding belongs to the design and is closed below. `https://reverb.herd.test` on port 443 failed from curl on this machine. Herd's stub for the name listens without TLS on `127.0.0.1:18080`, and nginx presented the `s340-tenant.test` certificate. A Reverb started with `--hostname=reverb.herd.test` passed the same check on port 8385. The same check failed for `rustfs.herd.test`, `database.herd.test`, and `reverb-dashboard.herd.test`. RustFS itself was not checked, so the presign host of Q6 is unverified. Herd 2.4.0 wrote that stub again at 23:33 on 2026-12-02. The proxy itself works on an internal plain port, since `ws://reverb.herd.test:18080` answers `101`. Herd's documented setting for a secured site is port 443 with `https`. The dashboard is the only one of the four services served on 443. It is a plain PHP site and does not carry the socket, since an upgrade on its name gets its own `404`. The Herd app itself holds the snippet `REVERB_PORT=443`, which points at port 443 as the intended route. Herd's nginx includes every file in its `Nginx` folder, so a hand-written secured vhost in front of port 18080 is possible.

**The cause, found on 2026-12-03.** This machine's intended front is the author's own Caddy container. It publishes loopback ports 80 and 443 and routes the Herd names to nginx on port 18080 with internal TLS. Its README makes Herd a loopback-only backend on 18080. It prescribes `herd-caddy-reapply --reapply-live` after every `herd restart`. That tool's last transaction is dated 2026-07-13. Herd's nginx holds loopback ports 80 and 443 with its stock vhosts, so Caddy receives nothing there. Herd answers the author's own `*.stands-macbook-pro.local` names with a `404` and a Herd certificate. Whether Caddy keeps ports 80 and 443 is the author's decision, and the reapply was not run.

**The reapply, attempted on 2026-12-03.** The author approved running `herd-caddy-reapply --reapply-live`. The tool stopped at its own validation gate, before the swap, so the live configuration is unchanged. Since 2026-07-16 `nginx.conf` pins its pid file to an absolute path. That file is root-owned, so `nginx -t` on the validation copy fails with permission denied. The `herd restart` inside the tool, run from the agent's shell, left the Herd app closed, and `open -a Herd` brought it back. The tool must therefore run from the author's own terminal. The `.test` names resolve through `/etc/resolver/test`, so this project needs no `/etc/hosts` entry. Caddy needs each site in `herd-sites.caddy`, which the tool's `--prepare-only` mode regenerates from Herd's `parked` and `proxies` inventories. Both spike sites are in that inventory.

**The tool, patched on 2026-12-03.** The author asked for the patch. Its validation step now rewrites two things into the validation copy only. The `pid` line goes to the validation folder. Herd 2.4.0's site mirror on privileged port 60, which a non-root `nginx -t` cannot bind, moves to port 18060. The live copy keeps port 60. The patch is in the chezmoi source and the installed copy, which are identical. The tool's own transform and validation modes were run on a copy, and `nginx -t` passed. The preflight copy was removed. The live step still has to run from the author's terminal.

**The reapply, done on 2026-12-03.** The author ran `herd-caddy-reapply --reapply-live` from the terminal at 03:33, and the tool printed the transaction `20261203T033301Z`. Herd's nginx then listened on `127.0.0.1:18080` and on port 60 only, and loopback ports 80 and 443 reached Caddy with no container restart. Caddy's site list still held the July sites, so both spike names failed the TLS handshake. `herd-caddy-reapply --prepare-only` regenerated that list with four more sites, the two spike sites among them. The running container kept the July file through its single-file mount, while a fresh mount read the new one. The reapply had replaced Herd's config directory, so the mount tracked the copy in the transaction's backup. That is the inode rule of the Caddy README, and it applies after every reapply. The config was checked in a one-off container, then `docker compose restart caddy` bound the mounts again. `make verify` then passed 43 checks and failed none. Three checks followed. The upgrade on `wss://reverb.herd.test` answered `101`. `https://rustfs.herd.test/` answered `403`, which is what an S3 service says to an unsigned root request. Both spike sites answered `200` with a certificate from Caddy's authority. In the automation browser `/app` mounted, the socket returned 19 ms later, and a push set the page to `REVOKED`. So the finding above is closed, and Q10 holds with Herd's own Reverb behind Caddy. Two things stay open. The server's publish to `https://reverb.herd.test` is not measured, and the presign flow is not exercised.

**One fault came with the overlay.** The guest redirect read `http://` again, although both binaries call `trust_proxies`. Herd's proxy config stamps `X-Forwarded-Proto` with its own scheme, and behind Caddy that is always `http`. A direct request to port 18080 with the header set to `https` proved it. So the overlay tool was patched a second time. Its transform now rewrites that line in four places to pass the front's value on. On a copy of the live config `nginx -t` passed. A second nginx on shifted ports answered `https://s340-tenant.test/login` with the header and `http://` without it. The live step had not run at that point, so the live redirect still said `http://`, and Caddy's own redirect brought the browser back to `https://`. The installed tool is `~/scripts/herd-caddy-reapply.sh`, reached from `~/.local/bin` through two links. The chezmoi source carries the same patch.

**Two findings about Herd itself.** Its service table shows `FPM-8.5` in state `error` while `FPM-8.5 (Debug)` is active, and PHP sites answer `502`. The regular pool runs when started by hand, and a PHP site answered `200` through it. So Herd's service manager ends the pool it starts. This has no effect on the spike. Each run of the reapply tool left 5.2 GB in its state directory, most of it a second copy of the Node installs under Herd's `nvm` folder.

**The third patch, proven on scratch copies.** The author asked for `nvm` to be left out. Both copies now skip that one top-level folder. The live step moves it from the old tree to the new one, so Herd keeps its Node installs. Rollback and `--restore-live` move it back. A transaction then holds about 454 MB. The live and restore modes ran on copies of tonight's pre-swap tree. They held a small fake `nvm`, a stub `herd` that only logs, and Herd's real `nginx -t`. A good run left `nvm` in the live tree under the same inode and out of both copies, and the restore moved it back. Three planted failures behaved. A failing `nginx -t` swapped nothing. A failing second `herd restart` and a failing `nvm` move both rolled back to the stock tree with `nvm` in place. The proof found one defect in the tool that is older than this work. The script sets `-e` without `-E`. So its `ERR` trap never ran for a failure inside a function, and `rollback()` was skipped when `herd restart` failed. The script now sets `-E`. In all, 48 checks passed.

**The live step, done on 2026-12-03 at 09:40.** The author ran `herd-caddy-reapply --reapply-live` from the terminal with all three patches in the tool. It took 18.8 seconds, against 51.8 the night before, and its transaction `20261203T094000Z` holds 454 MB. Herd's `nvm` folder sits in the live config directory and not in the backup. All three patches are in the live nginx tree: four lines pass the forwarded scheme on, and none is left as stock. The guest redirect reads `https://` again, and a browser reaches the login page after one redirect. Herd's nginx answers `http://` to a request that brings no header, which is the truth for plain HTTP. `wss://reverb.herd.test` still answers `101`, `https://rustfs.herd.test/` `403`, and both spike sites `200`, as does `myrustapp.test`. The site list was regenerated, though it had not changed. The config was checked in a one-off container, then the Caddy container was restarted. Its mount tracks the live file again. `make verify` passed 43 checks and failed none. In the browser a push set the page to `REVOKED`. Every change of 2026-12-03 to the overlay tool is live.
