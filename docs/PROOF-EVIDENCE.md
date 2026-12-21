# Proof evidence — LenaOS-Rattle session 2

Snapshot at the end of **round 28, 21 December 2026 12:00 GMT** — i.e.
**63/124 proved before round 29**. Generated from
`~/workspace/proactivity/lenaos-rattle/session2-logs/SESSION2-RESULTS.md`
(session 2 log, rounds 1–28) cross-checked against the on-disk
`components/` tree in this repo (124 component directories) and
`docs/CONVERSION-INVENTORY.md` for the not-covered categories.
Component names, counts and commit hashes below were script-extracted /
script-checked where the log allows it; anything the log does not record
is marked as a gap rather than filled in.

> **UPDATE PLACEHOLDER (round 29 onwards):** this file is a frozen
> snapshot at 63/124. When round 29 (and each later round) lands, update
> the headline count and basis in §1, append the new components to the
> table in §3 with round/date/differential, extend the commit and clause
> tables in §4–§5, and remove the newly proved names from the
> not-covered list in §7. Do not edit earlier rows to match a later
> state; if a component later regresses, record that as a new dated
> note. Next smallest-first queue named at the end of round 28:
> `ai-cmd` (1082 lines), `regex` (1095), `opus-hybrid` (1104),
> `bundle2-touch` (1110), `bundle2-notify` (1136); hard tail last
> (see §7.1). A users security slice was also queued next per Jeff.

## 1. Headline count and its basis

| Measure | Value at round 28 | Basis |
|---|---:|---|
| Proved components | **63/124 (50.8%)** | Components whose **proved build exited 0 on the VM** (Hetzner CCX43, Helsinki, Ubuntu 24.04, 16 cores / 61 GiB), cumulative over rounds 5–28. Denominator is the 124 directories under `components/`. |
| Unproved build | 124/124 (100%) | Last full unproved census, round 4 (census 10); repeated as “last census” thereafter, not re-run in full every round. |
| Contract clauses | 931 | Local preflight checker, `Preflight PASS 124 clean, 931 clauses` at round 28. Preflight is a static contract lint, **not** proof checking. |
| Demo binary | `lena_main`, 851,312 bytes, 64 components linked | **Unproved** demo build, sha256 `e455d74f48333f566f32cf65e83ad345a9aff82d315685fe4f5d0c9e558835b6` (verified local = VM). Not a full OS image; no release published. |
| LenaOS-Rattle head | `2f545d0` | Pushed round 28 (`05dd231 -> 2f545d0`, 5 batches, 26 files); heads verified on GitHub per the log. |
| LenaOS head (bug merges) | `458b76e` | Pushed round 28 (`3353bd0 -> 458b76e`, 10 files). |

Basis caveats that change how the headline should be read:

- **Denominator includes 7 re-export shims.** Script check of
  `components/*/src` line counts finds 7 components of 3–4 lines that
  only re-export a merged crate: `image`, `vp8`, `opus-celt-alloc`,
  `opus-celt-energy`, `opus-celt-pvq`, `opus-celt-rate`,
  `opus-celt-synth` (bodies merged into `image-merged` /
  `opus-celt-merged` in round 3 to break dependency cycles). On a
  “real components only” basis the same numerator is 63/117 (53.8%).
  The log's basis, used everywhere else in this file, is 63/124.
- **“Proved” means the proved build passed for that component as
  written, against its contracts as written.** It is not a claim that
  the contracts capture every property that matters, nor that host
  stubs, `#[unconfined]` functions or placeholder bodies are the real
  thing (see §6 caveats: `aes` placeholder, platform/rng host stubs,
  `users`/`login-screen` pinned security findings).
- **Smallest-first sequencing.** From round 25 (explicitly Jeff's
  direction, round 27) components were taken smallest/most-likely
  first, hard tail last. 50.8% of components is therefore **not**
  50.8% of the code or of the difficulty: the unproved remainder
  includes the largest components (`layout`, `js`, `desktop-ui`,
  `browser-session`, `image-merged`, `browser-render`, `css`, …).
- Rounds 17–20 were **local-only preparation** (no VM, no proofs;
  proved count stayed 27/124). Their components only count from the
  round 21–24 proved builds.
- No clause was weakened to pass, per the log each round; false
  clauses were corrected only with counterexamples recorded (e.g.
  round 24 `ai-math` `x<result+1` false at x=2^24; round 17 TLSF
  ∀-ghost clauses false as stated, corrected to existential — TLSF
  still unproved, §7.2).

## 2. How the count grew

| Round | When (Dec 2026) | Proved (cumulative) | What happened |
|---|---|---:|---|
| 1–4 | 20 Dec 22:40–23:56 | 0/124 | Unproved census 16/122 → 52 → 58 → 99/124 → **124/124**; proved builds 0 pass (contract/spec errors). Denominator grew 122 → 124 as merged crates were added in round 3. |
| 5 | 20 Dec 23:56–21 Dec 00:21 | 1/124 | AnTT auto-tactic + `proofs/`/`specs/` copy fix; proved census 11: `shared-types` first proved. |
| 6 | 21 Dec 00:21–00:50 | 1/124 | Proved-target naming/scope root cause fixed; census partial, no new proved. |
| 7 | 21 Dec 00:51–01:22 | 2/124 | `sha256` proved exit 0. |
| 8 | 21 Dec 01:22–01:35 | 2/124 | Census 12 finished: 2/124 (sha256, shared-types). |
| 9 | 21 Dec 01:35–02:00 | 3/124 | `syscall` proved. |
| 10 | 21 Dec 02:00–02:16 | 4/124 | Census 13 finished 3/124; then `platform` proved. |
| 11 | 21 Dec 02:16– | 8/124 | sha1, sha384, aes (placeholder), chacha20-poly1305. |
| 12 | 21 Dec 02:43– | 12/124 | blake2s, hkdf, hid-report, accessibility-state-machine. |
| 13 | 21 Dec 02:54– | 16/124 | rng, bidi, net-arp, tokenizer. |
| 14 | 21 Dec 03:12– | 16/124 | Local only (SSH denied at egress proxy); preparation + differentials, nothing proved. |
| 14 sync | 21 Dec 03:20– | 19/124 | net-ntp, net-udp, opus-range proved on VM. |
| 15 | 21 Dec 03:25– | 21/124 | net-dns, bignum. |
| 16 | 21 Dec 03:36– | 27/124 | x25519, ecdsa, fs-vfs, opus, rsa, initrd. Push approval timed out; parked. |
| 17–20 | 21 Dec 05:37–08:20 | 27/124 | Local-only preparation of 16 components + TLSF ghost correction; nothing proved, no push. |
| 21–23 | 21 Dec 08:34–09:25 | 33/124 (26.6%) | Parked push approved; ai-stream, ai-tools, net, net-ip, ota, appstore proved. |
| 24 | 21 Dec 09:23–10:45 | 43/124 (34.7%) | Ten more incl. x509 + testing; only pcm of the prepared 16 remained. |
| 25 | 21 Dec 10:45–11:00 | 48/124 (38.7%) | pcm + next four smallest. |
| 26 | 21 Dec 11:00–11:15 | 53/124 (42.7%) | Next five smallest. |
| 27 | 21 Dec 11:15–11:30 | 58/124 (46.8%) | Next five smallest. |
| 28 | 21 Dec 11:28–12:00 | **63/124 (50.8%)** | Next five smallest. Snapshot for this file. |

Exact end times for rounds 11–16 are not recorded in the log (headings
give start times only) — gap, not estimated here.

## 3. Proved components (63)

Differential = stripped-Rust differential checks recorded in the log
(latest count where a component was counted more than once). “—” means
**no differential count is recorded in the session-2 log** for that
component (mostly the early rounds); it does not mean no test exists —
121 of 124 components have a `tests/differential.rs` on disk at
snapshot time (script count), but the log only numbers some of them.

| # | Component | Round proved | Date/time window | Differential | Notes |
|---:|---|---|---|---|---|
| 1 | `shared-types` | 5 | 20 Dec 23:56–21 Dec 00:21 | — | first proved component; full proved census 11 |
| 2 | `sha256` | 7 | 21 Dec 00:51–01:22 | — | verified separately exit 0; census 12 later confirmed 2/124 |
| 3 | `syscall` | 9 | 21 Dec 01:35–02:00 | — | arg1/pid/tid narrowing casts clamped |
| 4 | `platform` | 10 | 21 Dec 02:00–02:16 | — | closure goals closed; volatile/MMIO host stubs (see caveats) |
| 5 | `sha1` | 11 | 21 Dec 02:16– | — |  |
| 6 | `sha384` | 11 | 21 Dec 02:16– | — | real bug: `total_len` plain `+=` overflow; merged `wrapping_add` to LenaOS |
| 7 | `aes` | 11 | 21 Dec 02:16– | — | **placeholder XOR, not real AES-GCM** — the proof covers the placeholder as written |
| 8 | `chacha20-poly1305` | 11 | 21 Dec 02:16– | — |  |
| 9 | `blake2s` | 12 | 21 Dec 02:43– | — |  |
| 10 | `hkdf` | 12 | 21 Dec 02:43– | — |  |
| 11 | `hid-report` | 12 | 21 Dec 02:43– | — |  |
| 12 | `accessibility-state-machine` | 12 | 21 Dec 02:43– | — | logged as “accessibility” |
| 13 | `rng` | 13 | 21 Dec 02:54– | — | BCM path only if `!hardware`; host stubs |
| 14 | `bidi` | 13 | 21 Dec 02:54– | — |  |
| 15 | `net-arp` | 13 | 21 Dec 02:54– | — |  |
| 16 | `tokenizer` | 13 | 21 Dec 02:54– | 61/61 |  |
| 17 | `net-ntp` | 14 sync | 21 Dec 03:20– | 17/17 | prepared in round 14 local work |
| 18 | `net-udp` | 14 sync | 21 Dec 03:20– | 31/31 | prepared in round 14 |
| 19 | `opus-range` | 14 sync | 21 Dec 03:20– | 28/28 | prepared in round 14 |
| 20 | `net-dns` | 15 | 21 Dec 03:25– | 32/32 | prepared in round 14 |
| 21 | `bignum` | 15 | 21 Dec 03:25– | 22/22 | prepared in round 14 |
| 22 | `x25519` | 16 | 21 Dec 03:36– | 13/13 | specs/proofs only; all-zero-secret / branchy-swap residue pinned in round-27 audit |
| 23 | `ecdsa` | 16 | 21 Dec 03:36– | — |  |
| 24 | `fs-vfs` | 16 | 21 Dec 03:36– | — |  |
| 25 | `opus` | 16 | 21 Dec 03:36– | — |  |
| 26 | `rsa` | 16 | 21 Dec 03:36– | — |  |
| 27 | `initrd` | 16 | 21 Dec 03:36– | — |  |
| 28 | `ai-stream` | 21 | 21 Dec 08:34–09:25 block | 54/54 | prepared round 18 |
| 29 | `ai-tools` | 21 | 21 Dec 08:34–09:25 block | 82/82 | prepared round 19 |
| 30 | `net` | 22 | 21 Dec 08:34–09:25 block | 37/37 | prepared round 19 |
| 31 | `net-ip` | 23 | 21 Dec 08:34–09:25 block | 48/48 | prepared round 19 |
| 32 | `ota` | 23 | 21 Dec 08:34–09:25 block | 53/53 | prepared round 20 |
| 33 | `appstore` | 23 | 21 Dec 08:34–09:25 block | 45/45 | prepared round 20 |
| 34 | `bundle2` | 24 | 21 Dec 09:23–10:45 | 342/342 |  |
| 35 | `gguf` | 24 | 21 Dec 09:23–10:45 | 213/213 |  |
| 36 | `graphics` | 24 | 21 Dec 09:23–10:45 | 115/115 |  |
| 37 | `imdct-fft` | 24 | 21 Dec 09:23–10:45 | 56/56 |  |
| 38 | `webm` | 24 | 21 Dec 09:23–10:45 | 56/56 |  |
| 39 | `sbc` | 24 | 21 Dec 09:23–10:45 | 20/20 |  |
| 40 | `ai-eval` | 24 | 21 Dec 09:23–10:45 | 56/56 |  |
| 41 | `ai-math` | 24 | 21 Dec 09:23–10:45 | 39 (no denominator recorded) |  |
| 42 | `x509` | 24 | 21 Dec 09:23–10:45 | 42/42 | testing's dependency |
| 43 | `testing` | 24 | 21 Dec 09:23–10:45 | 47/47 | proved unchanged once x509 passed |
| 44 | `pcm` | 25 | 21 Dec 10:45–11:00 | 22/22 |  |
| 45 | `locale-catalogue` | 25 | 21 Dec 10:45–11:00 | ALL PASS, exhaustive (no count) | logged as “locale” |
| 46 | `websocket` | 25 | 21 Dec 10:45–11:00 | 137/137 |  |
| 47 | `bundle2-wallpaper` | 25 | 21 Dec 10:45–11:00 | 815/815 | logged as “wallpaper” |
| 48 | `net-tcp` | 25 | 21 Dec 10:45–11:00 | 145/145 |  |
| 49 | `net-socket` | 26 | 21 Dec 11:00–11:15 | 158/158 |  |
| 50 | `vault` | 26 | 21 Dec 11:00–11:15 | 126/126 |  |
| 51 | `brotli` | 26 | 21 Dec 11:00–11:15 | 684/684 |  |
| 52 | `net-dhcp` | 26 | 21 Dec 11:00–11:15 | 158/158 |  |
| 53 | `ext2` | 26 | 21 Dec 11:00–11:15 | 77/77 |  |
| 54 | `bundle2-facepin` | 27 | 21 Dec 11:15–11:30 | 145/145 |  |
| 55 | `bundle2-music` | 27 | 21 Dec 11:15–11:30 | 88/88 |  |
| 56 | `users` | 27 | 21 Dec 11:15–11:30 | 128/128 | security findings pinned at the time (default accounts, fast hash, exposed hashes, no lockout); proof is not a security sign-off |
| 57 | `tts` | 27 | 21 Dec 11:15–11:30 | 13/13 |  |
| 58 | `install` | 27 | 21 Dec 11:15–11:30 | 99/99 |  |
| 59 | `bundle2-podcast` | 28 | 21 Dec 11:28–12:00 | 115/115 | first attempt |
| 60 | `login-screen` | 28 | 21 Dec 11:28–12:00 | 112/112 | second attempt; auth policy pinned, awaiting Jeff |
| 61 | `folder-model` | 28 | 21 Dec 11:28–12:00 | 213/213 | second attempt |
| 62 | `cookies` | 28 | 21 Dec 11:28–12:00 | 93/93 | third attempt |
| 63 | `ai-knowledge` | 28 | 21 Dec 11:28–12:00 | 94/94 | third attempt |

## 4. Commits

Short hashes as recorded in the log. “Batches” = approval-batched
pushes. Gaps in the chain are marked; they are gaps in the log, and
this file does not invent the missing links.

| Round | LenaOS-Rattle `main` | LenaOS `master` (bug merges) |
|---|---|---|
| 2 | `cde4c94` (6 batches) | — |
| 3 | `cde4c94 -> b4c5d50` (12 batches) | — |
| 4 | `b4c5d50 -> 9d9f9a8` (10 batches, all 124 `lib.rt`) | — |
| 5 | `9d9f9a8 -> 09d53dc` (8 batches) | — |
| 6 | `09d53dc -> f4e7d4d` (19 batches) | — |
| 7 | `f4e7d4d -> 1c4b017` (4 batches) | — |
| 8 | `1c4b017 -> b0c9b28` (3 batches) | — |
| 9 | `b0c9b28 -> db9193d` (3 batches) | — |
| 10 | no push recorded in log (gap) | merges described, no hash recorded (gap) |
| 11 | `ee26cc4 -> b94d60b -> 6a2a8b7` (2 batches; how `db9193d` reached `ee26cc4` not recorded — gap) | `-> 466cf37` |
| 12 | `-> 9cddbab` (start hash not recorded — gap) | `-> f7e5847` |
| 13 | `9cddbab -> f6c224d -> 6b39555` | `f7e5847 -> a66586f` |
| 14–14 sync | no push recorded (gap) | merges described; round-14 merge later cited as `bc7b643` |
| 15 | `b17aed2 -> 0bc1c44 -> a372043` (2 batches; start of chain not explained in log) | none needed |
| 16 | push parked (approval timed out) | local merges only |
| 17–20 | no push (local only, on top of parked round 16) | local merges in `~/workspace/lenaos-bugfix` |
| 21–23 | round 16: `a372043 -> c65197a -> 1749433 -> 0f2810e -> a15f49d` (4 batches, 24 files); rounds 17–23: `a15f49d -> 9110144` (18 batches, 78 files) | `bc7b643 -> 8ab8418`, then `8ab8418 -> 4449ad0 -> a442f68 -> 745a1ba -> 18d2d02` (14 files) |
| 24 | `9110144 -> 7ea345a` (9 batches, 35 files) | `18d2d02 -> d863cbc` (4 files) |
| 25 | `7ea345a -> 045b1d8` (6 batches, 23 files) | `d863cbc -> 88b46e0` (3 files) |
| 26 | `045b1d8 -> 3e67627` (5 batches, 26 files) | `88b46e0 -> 98257f4` (7 files) |
| 27 | `3e67627 -> 05dd231` (5 batches, 26 files) | `98257f4 -> 3353bd0` (11 files) |
| 28 | `05dd231 -> 2f545d0` (5 batches, 26 files) | `3353bd0 -> 458b76e` (10 files) |

Heads were verified on GitHub after most pushes from round 21 on
(log wording varies: “heads verified on GitHub” / “heads from push
results” in round 25). This snapshot was generated locally from the
log and the on-disk tree; the local checkout used for generation was
not itself a git working copy, so hashes were **not** independently
re-verified against GitHub for this file — gap.

## 5. Contract clauses (preflight) and differentials

### 5.1 Clause counts

Preflight is the local static contract lint (`tools/preflight/`);
PASS means the contracts parse/lint clean across the stated scope.
It is not the prover. Counts are total clauses unless “touched” is
stated.

| Round | Preflight result |
|---|---|
| 1 | PASS 122 clean (no clause count recorded) |
| 2 | PASS 122 clean (no clause count recorded) |
| 3 | PASS 124 clean (no clause count recorded) |
| 4 | PASS 124 clean, 598 clauses |
| 5 | PASS 124 clean, 598 clauses |
| 6 | PASS 124 clean, 603 clauses |
| 7 | not recorded (gap) |
| 8 | PASS 124 clean, 605 clauses |
| 9 | not recorded (gap) |
| 10 | PASS 124 clean, 606 clauses |
| 11 | PASS 7 touched (no clause count recorded) |
| 12 | PASS 5 touched, 121 clauses (touched scope only) |
| 13 | PASS 9 touched, 88 clauses (touched scope only) |
| 14 | PASS 124 clean, 650 clauses |
| 15 | PASS 124 clean, 651 clauses |
| 16 | PASS 124 clean, 738 clauses |
| 17 | PASS 124 clean, 738 -> 761 clauses |
| 18 | PASS 124 clean, 761 -> 767 clauses |
| 19 | PASS 124 clean, 767 -> 778 clauses |
| 20 | PASS 124 clean, 778 -> 806 clauses |
| 21–23 | PASS 124 clean, 837 clauses |
| 24 | PASS 124 clean, 855 clauses |
| 25 | PASS 124 clean, 871 clauses |
| 26 | PASS 124 clean, 902 clauses |
| 27 | PASS 124 clean, 925 clauses |
| 28 | PASS 124 clean, 931 clauses |

### 5.2 Differentials and regression tests

- Method (Jeff, 21 Dec 08:41–08:43, standing from then on): boundary
  values limit−1 / limit / limit+1, plus about three seeded-random
  values across the good range, two above and two below the boundary
  (deterministic seed), plus the storage type's own boundaries and a
  halfway value to each end of the valid range (e.g. valid 100–200 in
  int16: also −32768, +32767, ≈−16334, ≈+16484).
- Per-component differential counts are in §3 where the log records
  them. Largest recorded: `bundle2-wallpaper` 815/815, `brotli`
  684/684, `bundle2` 342/342, `folder-model` 213/213, `gguf` 213/213.
- LenaOS host regression tests for merged bugs (separate from
  differentials): round 24 `rattle_round24_host_test.rs` 76/76;
  round 26 `rattle_round26_host_test.rs` 273/273 plus regression-audit
  96 checks over ~35 highest-risk groups (audit of rounds 9–25 found
  84 grouped merged bugs); round 27 audit 2: 38 groups, 151 checks;
  round 28 host regressions 45+33+30+30+133 across the five
  components. `cargo check -p kernel` exit 0 after merges (16
  pre-existing warnings) where recorded.
- Gaps: no differential count in the log for 20 of the 63 proved
  components (the “—” rows in §3, mostly rounds 5–12 and 16);
  `ai-math` recorded as “39” with no denominator; `locale-catalogue`
  as exhaustive ALL PASS with no count. Early-round differential
  totals for the first translation pass are not in the session-2 log
  and are not claimed here.

## 6. Caveats on what “proved” covers

- `aes` is a **placeholder XOR**, not real AES-GCM (log, round 11).
  Its proof is about the placeholder.
- Host stubs: `platform` volatile/MMIO and ACPI suspend are
  validate-then-refuse host stubs; `rng` BCM MMIO and
  `app-isolation` VT-d MMIO (unproved) likewise; 384 `println`
  functions were marked `#[unconfined]` with `#[total]` removed in
  round 5. Proved components containing such edges are proved with
  those edges stubbed/unconfined, not with real hardware behaviour.
- `platform` is excluded from the `lena_main` demo binary: foreign
  `s3_suspend_asm` needs `--image` (rounds 8–9). The binary is an
  unproved demo linking 64 components at round 28 — one more than the
  proved count, because it also links unproved components (it has
  linked e.g. `tlsf-allocator` and `fat-read-path` since round 9).
  Binary linkage is not proof.
- Pinned findings inside proved components (round 27 audit residue):
  heap provenance, `sys_read`/`sys_write` `from_raw_parts` in LenaOS
  Rust (not merged, separate decision), `x25519` all-zero secret not
  rejected / branchy swap, `imdct-fft` findings, plus `users` and
  `login-screen` auth-policy findings noted in §3.
- Real bugs found by proving were merged back to LenaOS Rust with
  regression tests from round 26 as a standing rule; earlier merges
  are described per round in the log but not every one has a named
  regression test in the log — gap.

## 7. Not covered

### 7.1 Unproved components (61 of 124)

Script-derived: all `components/` directories minus the 63 in §3.

`ai-ask`, `ai-cmd`, `app-isolation`, `backup`, `bluetooth`, `browser-render`, `browser-session`, `bundle1`, `bundle2-drive`, `bundle2-notify`, `bundle2-selftest`, `bundle2-smb`, `bundle2-touch`, `bundle2-vnc`, `bundle2-wireguard`, `css`, `dequant`, `desktop`, `desktop-apps`, `desktop-ui`, `exfat-read`, `exfat-write`, `ext4-read`, `ext4-write`, `fat-read-path`, `fat32-write`, `fs-boot-disk`, `html`, `http-client`, `image`, `image-merged`, `js`, `layout`, `matmul`, `mp3`, `opus-celt-alloc`, `opus-celt-energy`, `opus-celt-merged`, `opus-celt-pvq`, `opus-celt-rate`, `opus-celt-synth`, `opus-hybrid`, `opus-silk`, `opus-silk-synth`, `pdf`, `permissions`, `piper`, `regex`, `revocation`, `scheduler`, `setup`, `tls-client`, `tls-server`, `tlsf-allocator`, `transformer`, `ttf`, `video`, `vorbis`, `vp8`, `wasm`, `whisper`

Of these, 7 are the re-export shims named in §1 (`image`, `vp8`,
`opus-celt-alloc`, `opus-celt-energy`, `opus-celt-pvq`,
`opus-celt-rate`, `opus-celt-synth`) whose bodies live in
`image-merged` / `opus-celt-merged` — so 54 unproved real components.
Next queue and hard tail as named at round 28: next smallest-first
`ai-cmd`, `regex`, `opus-hybrid`, `bundle2-touch`, `bundle2-notify`;
hard tail last — TLSF, `transformer`, `video`, `desktop`, `vorbis`,
`html`, `whisper`, `wasm`, `opus-celt-merged`, `css`,
`browser-render`, `image-merged`, `browser-session`, `desktop-ui`,
`js`, `layout`. (That hard-tail list is the log's; it is not
exhaustive of the 61.)

### 7.2 TLSF allocator (`tlsf-allocator`) — the hard case

Unproved throughout session 2, core **not stubbed**. Error count
trajectory in the log: 59 errors (round 15) → 44 (round 16) → 48
after the round-17 existential-ghost correction (regression-checked
round 21: 48 errors, of which **28 are raw-pointer ownership
“no-rule” goals**). Round 17 audit showed the original ∀-ghost
clauses were false as stated (Heap fields do not determine the ghost
state; counterexamples model-checked in Python) and corrected them to
a single existential ghost witness plus exactness predicates; ghost
ownership vocabulary (spans, header/footer/link words) was added, but
the starred `bytes_at` / `impl Owns` syntax was deliberately not
guessed locally. 28 raw-pointer deref sites are censused with the
span each must own; migration order and the `validate`
ReadableWindow decision are in
`components/tlsf-allocator/OWNERSHIP-REDESIGN.md`. Until the ownership
redesign is proved on the VM, there is no proof claim for the
allocator at all — despite it being linked into the demo binary.

### 7.3 Kernel / assembly

Rattle targets x86-64 Linux userspace only (no freestanding, ARM/Pi or
inline-assembly target), so LenaOS-Rattle is userspace within
Unix/Linux, not a bootable kernel. Per `docs/CONVERSION-INVENTORY.md`
(counted 19 Dec 2026, in-scope `kernel/`+`shared/`+`bootloader/`+
`system/`, 313 files / 270,094 lines): **KERNEL-ONLY** is 50 files /
23,985 lines (8.9% of in-scope lines; 44 Rust files / 23,542 lines) —
arch, boot, MMIO/port drivers, page tables, context switching,
panic/halt, and `kernel/src/main.rs`. Out of that inventory's scope
entirely: `arch/` (76 Rust files, 26,466 lines), `kernel-pi/`
(6 files, 1,340 lines), `bootstub/`, `tests/`, `tools/`, `scripts/`,
`docs/` — so the whole-repo kernel-only share is larger than 8.9%.
None of this is translated or proved; on Linux the host kernel
provides it. Assembly specifically: no inline asm in Rattle;
`platform`'s `s3_suspend_asm` is foreign and excluded from the demo
binary (needs `--image`).

### 7.4 HTML / JS apps unchanged

Per the same inventory: **HTML-UNCHANGED** is 112 files / 45,597
lines (16.9% of in-scope lines) — `system/` apps/games/service
workers/manifests (111 files / 42,365 lines) plus
`kernel/src/common/browser/prelude.js` (3,232 lines). These run
as-is behind the `LenaOS.*` door; they are not translated to Rattle
and carry no proof. (The browser *engines* — `html`, `css`,
`layout`, `js`, `wasm` components — are a different thing: translated
but still unproved, §7.1.)

### 7.5 Generated data

Per the same inventory: **GENERATED-DATA** is 31 files / 20,842
lines (7.7%; 10 Rust files / 14,718 lines) — font atlases, icon pixel
arrays, the Brotli dictionary, Mozilla root store, locale/eval/
catalogue data, test fixtures. Regenerate or copy, never
hand-translate; no proof claim. Caveat from the inventory: 494 of
those “lines” are newline bytes in 9 binary PNGs, not source lines.
For scale, the convertible surface was CONVERT 73 files / 127,120
lines plus HOST-SHIM 47 files / 52,550 lines (179,670 Rust lines,
82.4% of in-scope Rust).

### 7.6 Other gaps in the evidence itself

- Per-component proved-build logs/exit timestamps are not in this
  repo; the log references VM log tarballs (`logs*.tgz`,
  `logs-r*.tgz`) in the session-2 logs folder. This file rests on the
  log's recorded exit-0 claims, not on re-running the prover.
- Commit-chain gaps listed in §4 (rounds 10, 11, 12, 14) and hashes
  not re-verified against GitHub for this snapshot.
- Clause-count gaps listed in §5.1 (rounds 7, 9; touched-only scopes
  in rounds 12–13).
- Differential-count gaps listed in §5.2 (20 proved components with
  no count in the log).
- No full proved census was re-run after census 13 (round 10);
  later counts are cumulative per-component exit-0 results. A
  regression in an earlier component would only surface if it were
  rebuilt as a dependency or rechecked — the log does not record a
  full re-verification at 63/124.
- No binary release, no OS image, no Pi/ARM target, and no
  hardware verification are claimed anywhere in the log.

## 8. Sources

- `~/workspace/proactivity/lenaos-rattle/session2-logs/SESSION2-RESULTS.md`
  — primary source: rounds, proved counts, commits, clauses,
  differentials, binary hashes.
- `components/` in this repo — denominator (124), unproved list and
  re-export-shim detection script-derived at snapshot time;
  `tests/differential.rs` count (121) likewise.
- `docs/CONVERSION-INVENTORY.md` — kernel-only / HTML-unchanged /
  generated-data figures in §7.3–§7.5 (19 Dec 2026 count; not
  re-counted for this file).
- `components/tlsf-allocator/OWNERSHIP-REDESIGN.md` — TLSF migration
  plan referenced in §7.2.

## Round 29 update (21 Dec 2026)

Proved now **64/124 (51.6%)**: bundle2-notify newly proved exit 0;
users and login-screen re-proved exit 0 after the security slice
(first-boot details, PBKDF2-HMAC-SHA256 100k salted, hashes private,
5-failure 1-hour persisted lockout, replace_all_with_admin setup-only).
ai-cmd, regex, opus-hybrid, bundle2-touch prep landed with bugs fixed
both sides but not yet proved (1-2 errors each at round close).
Preflight enhanced: 22 bug-class warning checks, 934 clauses,
0 errors, 100 warnings. Book integration queued next slice.
