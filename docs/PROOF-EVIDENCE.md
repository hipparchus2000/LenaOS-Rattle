# Proof evidence — LenaOS-Rattle session 2

Final snapshot at the end of **round 37, 22 December 2026** — i.e.
**124/124 proved (100%)** (see the round-37 update at the end of this
file; §§2–6 and §7.1/§7.3–§7.6 below remain the round-30 snapshot,
with round updates appended, while the §1 summary table and §7.2 are
updated to the final state). The round-30 snapshot was
**71/124 proved (57.3%)**: round 29 took the count 63 → 64
(`bundle2-notify`, with `users`/`login-screen` re-proved after the
security slice) and round 30 took it 64 → 71 (`ai-cmd`, `regex`,
`bundle2-touch`, `scheduler`, `backup`, `opus-silk`, `exfat-read`).
Generated from
`~/workspace/proactivity/lenaos-rattle/session2-logs/SESSION2-RESULTS.md`
(session 2 log, rounds 1–29; round 30 proved/blocked results as
reported at round close, cross-checked against the VM logs named in
the round-30 update at the end of this file) cross-checked against the on-disk
`components/` tree in this repo (124 component directories) and
`docs/CONVERSION-INVENTORY.md` for the not-covered categories.
Component names, counts and commit hashes below were script-extracted /
script-checked where the log allows it; anything the log does not record
is marked as a gap rather than filled in.

## 1. Headline count and its basis

| Measure | Value at round 37 (final) | Basis |
|---|---:|---|
| Proved components | **124/124 (100%)** | Components whose **proved build exited 0 on the VM** (Hetzner CCX43, Helsinki, Ubuntu 24.04, 16 cores / 61 GiB), cumulative over rounds 5–37 (71 at round 30, 113 at round 36, +11 round 37, last `tlsf-allocator` tlsf67 exit 0). Denominator is the 124 directories under `components/` (includes 7 re-export shims; real-components basis 117/117). |
| Unproved build | 124/124 (100%) | Last full unproved census, round 4 (census 10); repeated as “last census” thereafter, not re-run in full every round. |
| Contract clauses | 1525 | Local preflight checker full run at round 37 close: 124 components scanned, 1525 contract clauses, 0 errors, 23 warnings, PASS (round 36: 1404 clauses, 43 warnings; round 30: 956 clauses, 98 warnings). Preflight is a static contract lint, **not** proof checking. |
| Demo binary | `lena_main`, 2,257,768 bytes | **Unproved** demo build (`proved = False`), sha256 `87f19c9f850a9dd94ee291eab49bc28eea5b79ad2df8376711b8eb8c83a1a549` (verified local = VM, runs exit 0, final line `r37 css=true html=true deq=1 layout=true js=4 heap_total=0`). Deps now include `layout` + `js` (`tlsf-allocator` already linked); `platform` still excluded (§6). Not a full OS image; no release published. |
| LenaOS-Rattle head | round 37 not pushed at snapshot | Rounds 30–36 pushes are recorded in the round updates below; round-37 work was local/VM only at this snapshot — no push claimed. |
| LenaOS head (bug merges) | round 37 not pushed at snapshot | Round-37 bug merges local only at this snapshot. |

Basis caveats that change how the headline should be read:

- **Denominator includes 7 re-export shims.** Script check of
  `components/*/src` line counts finds 7 components of 3–4 lines that
  only re-export a merged crate: `image`, `vp8`, `opus-celt-alloc`,
  `opus-celt-energy`, `opus-celt-pvq`, `opus-celt-rate`,
  `opus-celt-synth` (bodies merged into `image-merged` /
  `opus-celt-merged` in round 3 to break dependency cycles). On a
  “real components only” basis the same numerator is 71/117 (60.7%).
  The log's basis, used everywhere else in this file, is 71/124.
- **“Proved” means the proved build passed for that component as
  written, against its contracts as written.** It is not a claim that
  the contracts capture every property that matters, nor that host
  stubs, `#[unconfined]` functions or placeholder bodies are the real
  thing (see §6 caveats: `aes` placeholder, platform/rng host stubs,
  `users`/`login-screen` pinned security findings).
- **Smallest-first sequencing.** From round 25 (explicitly Jeff's
  direction, round 27) components were taken smallest/most-likely
  first, hard tail last. 57.3% of components is therefore **not**
  57.3% of the code or of the difficulty: the unproved remainder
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
| 28 | 21 Dec 11:28–12:00 | 63/124 (50.8%) | Next five smallest. |
| 29 | 21 Dec 12:00–13:05 | 64/124 (51.6%) | `bundle2-notify` newly proved; `users` + `login-screen` re-proved after the Jeff-specified security slice; preflight gained 22 bug-class warning checks. |
| 30 | 21 Dec ~13:05–13:30 | **71/124 (57.3%)** | Seven more proved: `ai-cmd`, `regex`, `bundle2-touch`, `scheduler`, `backup`, `opus-silk`, `exfat-read`. Blocked: `dequant` (float semantics), `opus-hybrid` (celt-merged chain); `fat-read-path` huge-inode flag (see round-30 update). Snapshot for this file. |

Exact end times for rounds 11–16 are not recorded in the log (headings
give start times only) — gap, not estimated here.

## 3. Proved components (71)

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
| 64 | `bundle2-notify` | 29 | 21 Dec 12:00–13:05 | 38 (round-29 log) | newly proved round 29; linked into `lena_main` round 30 |
| 65 | `ai-cmd` | 30 | 21 Dec ~13:05–13:30 | 85 (round-29 log) | prep landed round 29 (1–2 errors at that close), proved round 30 |
| 66 | `regex` | 30 | 21 Dec ~13:05–13:30 | 348 (round-29 log) | false loop invariant fixed (name_len codepoints vs UTF-8 byte length, multibyte group names) |
| 67 | `bundle2-touch` | 30 | 21 Dec ~13:05–13:30 | 45 (round-29 log) | prep landed round 29, proved round 30 |
| 68 | `scheduler` | 30 | 21 Dec ~13:05–13:30 | — | bugs fixed both sides: AtTime bit-7 panic, mutate-before-save ghosts, id u32::MAX wrap, log-cap wipe, u64 overflows |
| 69 | `backup` | 30 | 21 Dec ~13:05–13:30 | — | bugs fixed both sides: legacy-path restore, `..` category bypass, grants rollback, duplicate/destination paths, newline injection, invalid schedule |
| 70 | `opus-silk` | 30 | 21 Dec ~13:05–13:30 | — | `specs.z_in` signed-domain clauses; crafted pub fields clamped (frame_count > 12, subframes == 0) |
| 71 | `exfat-read` | 30 | 21 Dec ~13:05–13:30 | — | absurd bitmap/upcase lengths, cyclic walks, u64→u32 truncations fixed; huge INode (> u32::MAX) now refused (contrast FAT flag below) |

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
| 29 | `2f545d0 -> a251cb6` (5 batches, 38 files) | `458b76e -> 2a44e97` (2 batches, 13 files) |
| 30 | not pushed at snapshot (local/VM only) | not pushed at snapshot (local only); `cargo check -p kernel` exit 0, 16 warnings |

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
| 29 | PASS 124 scanned, 953 clauses, 0 errors, 100 warnings (22 bug-class warning checks added) |
| 30 | PASS 124 scanned, 956 clauses, 0 errors, 98 warnings, 91 components clean; findings by check: alloc-mul-unchecked=19, len-cast-narrow=13, missing-validation-gate=12, counter-overflow=10, len-sub-underflow=10, recursion-no-depth=9, clamp-unchecked-bounds=5, partial-cmp-unwrap=5, uncapped-alloc=4, drain-arith=3, nan-unsafe-reject=3, parts-index-unguarded=2, tautological-clause=2, shift-from-parsed=1 |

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
  unproved demo linking 72 components at round 30 (64 at round 28;
  round 30 added `bundle2-notify`, `ai-cmd`, `regex`, `bundle2-touch`,
  `scheduler`, `backup`, `opus-silk`, `exfat-read`, all called from
  `main` and visible in its output line: `notify_paired=false
  regex_ok=true touch_present=false sched_year=1970 backup_cat=true
  silk_gain=81920 exfat_hash=49282`). 72 linked = 71 proved −
  `platform` + unproved `tlsf-allocator` and `fat-read-path` (linked
  since round 9). Binary linkage is not proof. Note the expanded
  `lena-main` target now lives in the VM workspace
  `/home/rattle/lena-build` (the 64-component main was ported there
  from `/home/rattle/lena-float`, whose component sources were stale
  for the round-30 set; the stale 5-component `lena-build/lena-main`
  was backed up on the VM before replacement).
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

### 7.1 Unproved components (53 of 124)

Script-derived: all `components/` directories minus the 71 in §3.

`ai-ask`, `app-isolation`, `bluetooth`, `browser-render`, `browser-session`, `bundle1`, `bundle2-drive`, `bundle2-selftest`, `bundle2-smb`, `bundle2-vnc`, `bundle2-wireguard`, `css`, `dequant`, `desktop`, `desktop-apps`, `desktop-ui`, `exfat-write`, `ext4-read`, `ext4-write`, `fat-read-path`, `fat32-write`, `fs-boot-disk`, `html`, `http-client`, `image`, `image-merged`, `js`, `layout`, `matmul`, `mp3`, `opus-celt-alloc`, `opus-celt-energy`, `opus-celt-merged`, `opus-celt-pvq`, `opus-celt-rate`, `opus-celt-synth`, `opus-hybrid`, `opus-silk-synth`, `pdf`, `permissions`, `piper`, `revocation`, `setup`, `tls-client`, `tls-server`, `tlsf-allocator`, `transformer`, `ttf`, `video`, `vorbis`, `vp8`, `wasm`, `whisper`

Of these, 7 are the re-export shims named in §1 (`image`, `vp8`,
`opus-celt-alloc`, `opus-celt-energy`, `opus-celt-pvq`,
`opus-celt-rate`, `opus-celt-synth`) whose bodies live in
`image-merged` / `opus-celt-merged` — so 46 unproved real components.
Hard tail last — TLSF, `transformer`, `video`, `desktop`, `vorbis`,
`html`, `whisper`, `wasm`, `opus-celt-merged`, `css`,
`browser-render`, `image-merged`, `browser-session`, `desktop-ui`,
`js`, `layout`. (That hard-tail list is the log's; it is not
exhaustive of the 53.)

### 7.2 TLSF allocator (`tlsf-allocator`) — proved as slab-table (round 37)

**Proved exit 0 on the VM, tlsf67, 22 Dec 2026** (log
`/tmp/r37-tlsf67.log`, `Build completed successfully`), 17 contract
clauses, no clause weakened. This is **not** a proof of the original
TLSF design: TLSF was retired and replaced on both sides with a
provable slab-table allocator (sorted block-descriptor table,
best-fit, split/coalesce, honest failure, double-free/foreign-pointer
no-op; directory/GUID name kept for census stability). History: the
TLSF core was unproved throughout rounds 1–36, core **not stubbed** —
59 errors (round 15) → 44 (round 16) → 48 after the round-17
existential-ghost correction (regression-checked round 21: 48
errors, of which **28 raw-pointer ownership “no-rule” goals**;
intrusive free lists alias user data, separation vocabulary not
exposed). Jeff's decision round 37: prove as-is bounded, else replace
both sides, never weaken contracts. It was stuck at 48, so TLSF was
retired; the slab-table design then took 67 proved-build attempts
(tlsf1–tlsf67), closing when both dealloc coalesce branches were
extracted src-side into one contracted `coalesce_pair` helper proved
standalone. Loop audit (in
`components/tlsf-allocator/CONTRACTS.md`): not a whole-proof loop
(counts fell 20 → 1, sites retired permanently), but a real local
grind-limit loop tlsf49–57 (nine builds, one subcase), broken by
structural decomposition tlsf58+ and the src extraction tlsf67.
Honest limit: the LenaOS kernel `heap.rs` mirror of `coalesce_pair`
is still pending — algorithm-identical, not yet structure-identical —
so this proves the Rattle component as written, not yet the kernel
heap byte-for-byte.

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
  no count in the log at round 28, plus `scheduler`, `backup`,
  `opus-silk`, `exfat-read` at round 30).
- No full proved census was re-run after census 13 (round 10);
  later counts are cumulative per-component exit-0 results. A
  regression in an earlier component would only surface if it were
  rebuilt as a dependency or rechecked — the log does not record a
  full re-verification at 71/124.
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

## Round 30 update (21 Dec 2026, ~13:05–13:30 GMT)

Proved now **71/124 (57.3%)** (64 + 7): `ai-cmd`, `regex`,
`bundle2-touch`, `scheduler`, `backup`, `opus-silk`, `exfat-read`
proved exit 0 on the VM. No push at snapshot; VM left up.

- **Preflight (full, local):** PASS — 124 components scanned, 956
  contract clauses, 0 errors, 98 warnings, 91 components clean
  (round 29: 953 clauses, 100 warnings). Warnings are bug-class lint,
  not proof and not failures.
- **Demo binary expanded:** `lena_main` 986,600 bytes, 72 components
  linked (was 851,312 bytes / 64), adding `bundle2-notify`, `ai-cmd`,
  `regex`, `bundle2-touch`, `scheduler`, `backup`, `opus-silk`,
  `exfat-read` — all eight called from `main`, output tail
  `notify_paired=false regex_ok=true touch_present=false
  sched_year=1970 backup_cat=true silk_gain=81920 exfat_hash=49282`,
  run exit 0 on VM and locally. sha256
  `5559900c2d4270fae1683bb4ba25a1176d87920b5ef0b814401e82436d8f4254`,
  verified local = VM at `session2-logs/lena_main`. Unproved demo
  (`proved = False`), not an OS image, no release.
- **LenaOS kernel:** `cargo check -p kernel` exit 0, 16 warnings.
- **`dequant` blocked — float semantics.** Proved build exit 1,
  14 errors (VM `dequant-r30c.log`): `NotNan (float_add binary32 …)`
  goals in the SSE2-style dot-product accumulators (`sum_sse2`).
  `InRange (floats (plain_float binary32))` facts on the operands do
  not by themselves discharge not-NaN of the sums; this needs float
  finiteness invariants / semantics work, not a tactic tweak. Not
  proved, not linked into the demo binary.
- **`opus-hybrid` blocked — celt-merged chain.** Proved build exit 1
  (VM `opus-hybrid-r30.log`): hybrid depends on the
  `opus-celt-energy` / `opus-celt-synth` re-export shims over
  `opus-celt-merged`, which is still unproved (hard tail), and on
  `opus-silk-synth`, whose proved build currently fails with 1 error
  (`∨` not in scope in a `requires` clause, `opus-silk-synth`
  `src/lib.rt:465`). Hybrid cannot prove until that chain does,
  however clean its own body is. Its unproved build passes.
- **`fat-read-path` huge-inode flag.** Proved build exit 1, 11 errors
  (VM `fat-read-path-r30.log`), and a behaviour flag carried forward:
  `fs_read`, `fs_lookup` and `fs_read_dir` truncate the inode with
  `inode.as_u64() as u32` (marked PRESERVED in the source), so an
  INode above `u32::MAX` aliases a low cluster (e.g. 2^32+5 reads
  cluster 5) instead of being refused. Round 30 fixed exactly this
  in `exfat-read` (huge INode now `InvalidArgument`, host regression
  `huge-inode-refused`); FAT has **not** had that fix and remains
  unproved — the flag stays open until FAT refuses huge inodes the
  same way and its proved build passes. FAT is nevertheless linked
  into the unproved demo binary (since round 9), which is linkage,
  not proof.

## Round 31 update (21 Dec 2026, ~13:35–14:10 GMT)

Proved now **76/124 (61.3%)** (71 + 5): `fat-read-path`,
`tls-server`, `bundle2-wireguard`, `ext4-read`, `revocation`
proved exit 0 on the VM. First-attempt pass 0/7 slices (baselines:
fat 11 tactic fns, transformer 7 syntax, tls-server 1 specs,
wireguard 1 parse, ext4 5 syntax, revocation 17 errors, dequant
14 errors).

- **Preflight (full, local):** PASS — 124 scanned, 997 clauses,
  0 errors, 95 warnings, 92 clean (round 30: 956/98).
- **Demo binary:** `lena_main` 1,027,512 bytes, 76 linked
  (76 proved − platform + tlsf-allocator), sha256
  `54a5ff570ad7c6fc49b79b71c85a67eae9f7fef4341ecc326344e52abd26c508`
  verified local = VM, runs exit 0 both, tail
  `revoc=0 wg_on=false ext4_err=true tls_fp=95`. Unproved demo.
- **fat-read-path:** huge-INode truncation fixed both sides
  (refused InvalidArgument, reproduced pre-fix), offset/scan
  truncation, read_file alloc cap, false read_file clause corrected
  to existential with counterexample. Differential 12/12, host 9/9.
  LenaOS write/create/remove INode patterns left for follow-up.
- **tls-server:** re-translated from current LenaOS (findings already
  fixed there round crypto-2); differential 71/71, host 29/29.
- **bundle2-wireguard:** replay/counter/nonce-reuse, reserved bytes,
  allowed_ips validation, timestamp persistence, bind failure;
  differential 41/41, host 71/71.
- **ext4-read:** 128-byte inode metadata panic, INode truncation
  alias, geometry/walk caps; differential 49/49, host 16/16 real images.
- **revocation:** CRL/OCSP strict validation (extensions, trailing
  data, producedAt, hex fail-closed, freshness overflow);
  differential 77/77, host 152/152. Policy left for Jeff: CRL
  without nextUpdate has no age cap.
- **transformer NOT proved:** 15 errors/118 goals, 103 NotNan float
  (hard tail). Bugs merged both sides, differential 97/97, host 38/38.
- **dequant decision implemented (Jeff 13:36):** loud Err on
  non-finite weights/scales at load and dequant, no clamp-to-zero,
  Err feasible in all callers; NotNan goals 223 → 196, still
  14 errors, NOT proved. Differential 41/41, host 6/6.
  Duplicated dequant copies in matmul/whisper still old semantics.
- LenaOS `cargo check -p kernel` exit 0, 16 warnings.

## Round 31–32 update (21 Dec 2026)

Round 31: 71 → 76/124 proved (fat-read-path, tls-server,
bundle2-wireguard, ext4-read, revocation); pushed Rattle
7918178 -> bcb747e, LenaOS 7f27b96 -> 6ffff5b.
Round 32: 76 → **80/124 proved (64.5%)** — setup and
bundle2-selftest proved attempt 2, desktop-apps and http-client
attempt 3; first-attempt pass 0/6. opus-silk-synth (3 errors)
and ttf (1 error) remain unproved, float hard tail with
dequant/transformer/matmul; TLSF last. Preflight round 32:
124 components, 1022 clauses, 0 errors, 90 warnings, PASS
(lint, not proof). Demo binary rebuilt 860,616 bytes,
sha256 b78c953faafc664736643c48d564a3ed72d149ce6e08aeebc03c4378a1c35ec2
verified local = VM, runs ending png_len=82 tz_ok=true
http_init=true. Unproved demo, not an OS image.

## Round 33 update (21 Dec 2026)

Round 33: 80 -> **85/124 proved (68.5%)** — ai-ask proved
attempt 2; desktop, fs-boot-disk, mp3 and opus-silk-synth proved
attempt 3; first-attempt pass 0/7. ttf and video prepared but
blocked by unproved dependencies (image-merged, opus-celt-merged/
vorbis/vp8), hard tail. Preflight: 124 components, 1062 clauses,
0 errors, 83 warnings, PASS (lint, not proof). No clause weakened.
Demo binary expanded 1,232,016 bytes, 85 linked deps in BUILD
(86 grep incl. std), sha256
c435308c2148470e22098ac1b4eea4273469fefa618f615289b286cd0442406a
verified local = VM, runs ending silk_table=(129, 129).
Unproved demo, not an OS image.

## Round 34 update (21 Dec 2026)

Round 34: 85 -> **91/124 proved (73.4%)** — all six targets
proved exit 0 on the VM: bundle2-drive attempt 2; vorbis,
bundle2-smb and exfat-write attempt 3; fat32-write attempt 4;
tls-client attempt 6. First-attempt pass 0/6 (attempt-1 errors:
vorbis 14, tls-client 2, bundle2-smb 22, bundle2-drive 6,
exfat-write 19, fat32-write 3). Preflight: 124 components,
1117 clauses, 0 errors, 73 warnings, PASS (lint, not proof).
No clause weakened. Differentials: vorbis 39, tls-client 260,
smb 120, drive 68, exfat-write 69, fat32-write 61. Host
regressions: 12+80+120+25+23+23. Bugs merged both sides incl.
Drive plaintext secret/api_base redirection, SMB session/tree
gating, TLS client re-translation from current LenaOS, Vorbis
short-setup panic/PCM clipping, exFAT NoFatChain tail freeing,
FAT32 write INode truncation. Demo binary expanded 1,237,096
bytes, sha256
e6661a17989e4f7c92198aed27575cb62badee73bccef8ce2984ae34511fd7c6
verified local = VM, runs ending r34 vorbis_ilog=4 tls_now=true
smb=false drive=false exfat_hash=65 fat_name_err=true.
Unproved demo, not an OS image.


## Round 35 update — 21 December 2026

Proved **95/124 (76.6%)**, up from 91/124. Newly proved exit 0 VM:
bundle2-vnc (attempt 2), bluetooth (attempt 3), permissions
(attempt 4), piper (attempt 6). First-attempt pass 0/6.
pdf prepared/hardened, proved build blocked by image-merged
theorem failure (dependency), not pdf goals. html blocked:
recursive Element abstract in specs, no Model pattern; clauses
intact. Preflight 124, 1172 clauses, 0 errors, 64 warnings.
Binary 1,251,576 bytes, sha256
75f4154a34809f048eba7987ed2ac7a1a49cae8ae72dbc7733d9f924713fe277
verified local=VM, runs r35 vnc_bpp=4 piper_sig=0.5
bt_addr=06:05:04:03:02:01 perm_caps=1. Unproved demo.

## Round 36 update — 21 December 2026

Proved **113/124 (91.1%)**, up from 95/124. Dependency-aware
smallest-first, image-merged keystone first (Jeff 17:26). Newly
proved exit 0 VM: app-isolation, whisper, bundle1, image-merged,
ext4-write, opus-celt-merged, pdf, ttf, wasm, opus-hybrid, video,
plus 7 re-export shims image/vp8/opus-celt-alloc/energy/pvq/rate/
synth (real-components basis 106/117). First-attempt pass 0/7
initial targets; pdf/ttf proved first attempt after image unblock.
Preflight 124, 1404 clauses, 0 errors, 43 warnings. No clause
weakened; false clauses corrected with counterexamples.
Bugs merged LenaOS + regression both sides incl. ext4 gd count
wrap/caps, wasm wrapping casts/pages cap, opus-hybrid/video NaN
propagation, video TimestampScale wrap/inf click/seek casts,
image SVG NaN, celt allocation overflow shaping.
cargo check -p kernel exit 0, 28 warnings.
Binary expanded 1,780,256 bytes, sha256
bab006e91f065f60093c21358a4a2ed0df893853825aff60f482d5801f00b203
verified local=VM, runs r36 whisper_f16=1 bundle1_mic=false
iso_intent=1 ext4w_err=true wasm_err=true celt_cap=72 img_err=true
pdf_pages=0 ttf_cff=false hybrid_new=true video_seek=0.5.
Unproved demo. Remaining 11: html/css/layout/browser-render/
browser-session/desktop-ui/js (arena DOM next, Jeff 17:25),
dequant/transformer/matmul float tail, tlsf-allocator last.

## Round 37 update — 21–22 December 2026 (complete)

Proved **124/124 (100%)**, up from 113/124 (91.1%) at round 36
(real-components basis 117/117; denominator includes the 7
re-export shims, §1). Newly proved exit 0 on the VM, all 11
remaining components: `css`, `dequant`, `browser-session`,
`browser-render`, `desktop-ui`, `matmul`, `transformer`, `html`,
`layout`, `js`, `tlsf-allocator`. First-attempt pass **0/11**.
**Remaining unproved: none.**

- **Arena DOM:** `html` proved on the arena redesign (generation
  handles); `css`/`layout`/`browser-render`/`browser-session`/
  `desktop-ui`/`js` followed. Honest limit: the LenaOS-side arena
  migration is still pending (mapped in `ARENA-MIGRATION.md`) — the
  proof covers the Rattle components as written, not yet a migrated
  LenaOS DOM.
- **Float tail:** `dequant`, `matmul`, `transformer` proved after
  the loud-Err-on-non-finite semantics and caps (sample/axpy/matmul/
  transformer), bugs merged both sides. Flagged open, not fixed by
  this round: `whisper` NaN-x handling and `gguf` `get_u32`
  truncation remain pinned findings.
- **TLSF retired → slab-table, 67 attempts:** `tlsf-allocator`
  attempt 1 was 48 errors (28 raw-pointer no-rule). Per Jeff's
  decision (prove as-is bounded, else replace both sides, never
  weaken contracts) TLSF was retired and replaced with the
  slab-table allocator (§7.2); tlsf67 proved exit 0 on the VM
  (`Build completed successfully`, log `/tmp/r37-tlsf67.log`),
  17 clauses, closing move the src-side `coalesce_pair` extraction.
  Loop audit: not a whole-proof loop (counts fell 20 → 1, sites
  retired permanently), but a real local grind-limit loop
  tlsf49–57 (nine builds, one subcase), broken by structural
  decomposition tlsf58+ and the src extraction tlsf67. LenaOS
  `heap.rs` mirror of `coalesce_pair` still pending.
- **Bugs merged both sides** incl. css clamp/hex panic, layout
  `total_cmp`, js Infinity overflow, float sample/axpy/matmul/
  transformer caps, html arena, slab allocator.
- **Preflight (full, local):** PASS — 124 components, 1525 clauses,
  0 errors, 23 warnings (lint, not proof). No clause weakened.
- **Demo binary expanded:** `lena_main` 2,257,768 bytes, sha256
  `87f19c9f850a9dd94ee291eab49bc28eea5b79ad2df8376711b8eb8c83a1a549`
  verified local = VM, runs exit 0, final line
  `r37 css=true html=true deq=1 layout=true js=4 heap_total=0`.
  Deps now include `layout` + `js` (`tlsf-allocator` already
  linked); `platform` still excluded from the binary (foreign
  `s3_suspend_asm` needs `--image`, §6). **Unproved demo binary**
  (`proved = False`), not an OS image, no release published —
  binary linkage is not proof, and 124/124 proved components does
  not make this binary a proved OS.
- Round 37 not pushed at this snapshot; VM still up billing.
  Next: push batches, Beta 1.02 matrix, capture binaries/image
  with checksums before any VM deletion.
