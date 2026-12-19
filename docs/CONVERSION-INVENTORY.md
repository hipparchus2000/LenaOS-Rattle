# LenaOS → Rattle userspace conversion inventory

Counted 19 December 2026 from the on-disk tree at
`~/workspace/lenaos-beta/repo` (HEAD `5d18823bc2e9f31136835b01695fabfbb80f8cd1`;
the working tree was dirty, so this counts the files as they stood on disk,
not HEAD). Scope, as briefed: `kernel/`, `shared/`, `bootloader/`,
`system/`. Every file in scope is classified in the machine-readable
companion file, `conversion-inventory.tsv` (columns: `path`, `lines`,
`class`, `rationale`; paths are repo-relative). Line counts are `wc -l`
semantics (newline count), cross-checked: `find kernel shared bootloader
system -type f | wc -l` = 313 files and `wc -l` over them = 270,094 lines,
matching the TSV sums exactly.

Out of scope and **not** in these totals: `arch/` (76 Rust files, 26,466
lines — x86_64/aarch64/Pi arch and drivers, all KERNEL-ONLY in spirit),
`kernel-pi/` (6 Rust files, 1,340 lines), `bootstub/`, `tests/`, `tools/`,
`scripts/`, `docs/`. So the KERNEL-ONLY figure below is the kernel-only
share *of the briefed scope*; the whole-repo kernel-only share is larger.

## Totals by class

| Class | Files | Lines | % of in-scope lines |
|---|---:|---:|---:|
| CONVERT | 73 | 127,120 | 47.1% |
| HOST-SHIM | 47 | 52,550 | 19.5% |
| KERNEL-ONLY | 50 | 23,985 | 8.9% |
| HTML-UNCHANGED | 112 | 45,597 | 16.9% |
| GENERATED-DATA | 31 | 20,842 | 7.7% |
| **Total** | **313** | **270,094** | 100% |

Rust only (173 files, 217,915 lines — the actual translation surface):
CONVERT 72 files / 127,105 lines, HOST-SHIM 47 / 52,550, KERNEL-ONLY
44 / 23,542, GENERATED-DATA 10 / 14,718. CONVERT + HOST-SHIM =
179,670 lines, 82.4% of the Rust in scope; kernel-only Rust is 10.8%
and generated Rust data 6.8%.

By root: `kernel/` 173 files / 219,608 lines, `system/` 132 / 48,489,
`bootloader/` 4 / 1,484, `shared/` 4 / 513.

Caveat on GENERATED-DATA lines: 9 PNG icons/images are binary, so their
"lines" (494 of the 20,842) are newline bytes in binary data, not source
lines. The rest is real text data (font atlases, icon pixel arrays, the
Brotli dictionary, the Mozilla root store, locale/eval/catalogue data).

## Class definitions and judgement calls

- **CONVERT** — pure logic over buffers/values; becomes a Rattle
  userspace library or server core as-is in structure. Crypto, filesystem
  formats, browser engines/codecs, AI math, protocol state machines.
- **HOST-SHIM** — the logic converts, but the file today reaches for I/O
  (sockets, files, framebuffer, input, clock, entropy, persistence), so a
  thin Linux host shim owns that edge. Desktop, permissions, bundle2
  services, browser session/render, TLS client, HTTP client.
- **KERNEL-ONLY** — arch, boot, MMIO/port drivers, page tables, context
  switching, panic/halt. Stays in bootable LenaOS; on Linux the kernel
  already provides it. Includes `kernel/src/main.rs` (entry/init/main
  loop): its userspace role is replaced by the supervisor/host, not
  translated.
- **HTML-UNCHANGED** — `system/` apps/games/service-workers/manifests
  (111 files / 42,365 lines) plus `kernel/src/common/browser/prelude.js`
  (3,232 lines). They run as-is; only the `LenaOS.*` door behind them
  changes (kernel syscalls → capability IPC).
- **GENERATED-DATA** — generated tables/assets (fonts, icons, Brotli
  dictionary, TLS roots, i18n table, test fixtures, eval datasets).
  Regenerate or copy; never hand-translate.

Judgement calls worth knowing:

- The **network protocol stack** (arp/ip/tcp/udp/dhcp/dns/ntp, 10 files /
  4,832 lines) is CONVERT because it is pure packet-buffer logic — but in
  a Linux userspace product it is largely redundant: Linux provides the
  stack. Convert it late, or only where a verified-library claim is
  wanted. Same for Bluetooth packet logic in `platform/bluetooth.rs`
  (HOST-SHIM, 2,472 lines; BlueZ normally replaces it).
- `browser/render.rs` (4,895) is HOST-SHIM, not CONVERT: paint logic
  converts, but it is bound to framebuffer/fonts/form-control input.
  `browser/mod.rs` (5,401) is the session/fetch glue, likewise HOST-SHIM.
  The engines under them (html/css/layout/js/wasm/media) are CONVERT.
- `platform/permissions.rs` (2,321) is HOST-SHIM: the capability policy
  core is extractable and contract-worthy, but the file also persists
  grants/keys and drives prompts. It is the natural next policy slice
  after the supervisor.
- File-level classes hide mixed files. `platform/mod.rs`, `bundle1.rs`,
  `browser/mod.rs`, `desktop/ui.rs` and `main.rs` each mix pure policy
  with I/O or hardware; expect to split them at conversion time and
  reclassify the pieces. The TSV rationale names the dominant character.
- Rattle constraints (per `docs/PLAN.md`: no `asm!`, no `static mut`,
  no build scripts/proc macros, thin std) mean CONVERT is not
  copy-paste: kernel globals/`spin`/`lazy_static` become explicit state
  values (as the a11y slice already did), `alloc::` becomes `std::`, and
  `unsafe` hot spots (e.g. `ai/matmul.rs`) need safe rewrites or
  contracted boundaries.

## Already converted (in this repo)

All five are translated source, **unverified** — not compiled or proved
with Rattle yet (toolchain bootstrap pending; see each README). An
unproved build is never presented as verified.

| Component | Source in LenaOS | Converted artefact | Lines |
|---|---|---|---:|
| locale | `platform/i18n.rs` (279) + `i18n_table.rs` (89, GENERATED) + `Locale` in `platform/mod.rs`; catalogue `system/i18n/catalogue.txt` (90 lines in this snapshot) | `components/locale-catalogue/` (`i18n.rattle` 382, `locale.rattle` 226, `catalogue_table.rs` 180) | 788 |
| tlsf | `mm/heap.rs` (508, CONVERT) — wrapper `mm/allocator.rs` deliberately excluded as KERNEL-ONLY | `components/tlsf-allocator/src/heap.rt` | 579 |
| fat-read | read path of `fs/fat32/mod.rs` (1,947, CONVERT; write path not yet converted) | `components/fat-read-path/fat32_read.rattle` | 1,199 |
| a11y | accessibility listen/wake gate — **source files are not in this snapshot** (`platform/accessibility.rs`, `ai/wake.rs` absent; translated from a newer tree, commit `05ac45b` per its README, drawing on `bundle1.rs` §5 and `drivers/audio/mod.rs`) | `components/accessibility-state-machine/src/lib.rt` | 862 |
| supervisor | new policy code, no single LenaOS source file; replaces the session/capability role of `main.rs` + `syscall/mod.rs` + part of `permissions.rs` | `userspace/supervisor/src/lib.rt` | 187 |

## Conversion order (tranches)

Pure logic first, then policy, then services, then integration glue.
Files/lines are exact TSV sums for each tranche; CONVERT + HOST-SHIM
tranches partition the full 179,670 convertible lines with no overlap.
HTML-UNCHANGED (45,597) and GENERATED-DATA (20,842) need no tranche —
they carry over. KERNEL-ONLY (23,985) stays behind.

| # | Tranche | Files | Lines | Notes |
|---|---|---:|---:|---|
| 0 | Already done: locale, tlsf, fat-read, a11y, supervisor | — | — | Translated, unverified; compile/prove when toolchain exists |
| 1 | Crypto + TLS verify + shared types: `crypto/` CONVERT (12/2,679), `tls/x509.rs`+`tls/server.rs` (2/1,996), `shared/` CONVERT (3/273), `mm/heap.rs` done in tranche 0 | 17 | 4,948 (+508 done) | Smallest, highest contract value; test vectors are standard. `crypto/rng.rs` entropy shim lands in tranche 8 |
| 2 | Filesystem formats: `fs/` CONVERT — fat32 write path, exfat, ext2, ext4, initrd | 5 | 7,635 | Parser-hardening contracts (malformed image ⇒ error, never panic/OOB); fat-read already done, fuzz-differential against Rust |
| 3 | AI math/inference: `ai/` CONVERT — math, dequant, gguf, matmul, tokenizer, transformer, piper, whisper | 9 | 5,964 | Pure over weights/PCM/token buffers; host loads models. Numeric contracts are the hard part; differential vs Rust on fixed weights first |
| 4a | Browser document engines: html, css, layout, regex | 4 | 42,727 | Layout alone is 35,048 lines — the single biggest file in scope |
| 4b | Browser JS + WASM engines | 2 | 32,487 | js.rs 29,545 + wasm.rs 2,942; interpreter semantics, sandbox contracts |
| 4c | Browser media codecs: image, video, vp8, vorbis, opus family, webm, imdct_fft | 16 | 19,350 | Pure decoders; differential-test on fixture streams |
| 4d | Other pure engines: drivers CONVERT (mp3, pcm, tts, hid_report, bidi, ttf) + platform CONVERT (pdf, sbc; i18n done) | 9 | 8,669 | Codecs/text/PDF; can interleave with 4a–4c by appetite |
| 5 | Desktop + policy (HOST-SHIM): desktop/ + graphics + login_screen (5/7,790); permissions, users, setup, syscall→IPC, scheduler (5/4,859) | 10 | 12,649 | Policy cores first (permissions next after supervisor), drawing behind canvas/input shim |
| 6 | Platform + services (HOST-SHIM): platform/ rest (7/9,050 — appstore, backup, bluetooth, bundle1, mod, revocation, vault), bundle2/ (12/9,804), install/ota/testing (3/1,907) | 22 | 20,761 | Each is a Hurd-style server behind capability IPC; convert per-service, restartable |
| 7 | Network stack (optional on Linux): `net/` CONVERT protocol logic | 10 | 4,832 | Only if a verified stack is wanted; Linux normally replaces it |
| 8 | Integration glue (HOST-SHIM): browser mod/render (2/10,296), ai orchestration (6/3,542), net/http/tls-client/socket/rng edges (5/3,752), fs VFS/boot-disk glue (2/1,550) | 15 | 19,140 | The shims themselves; shrink as tranches 1–6 land. Browser glue is the long pole here |

Scale check: browser CONVERT alone is 94,564 lines (22 files) — 74% of
all CONVERT lines — and `layout.rs` + `js.rs` together are 64,593 lines,
50.8% of CONVERT. Everything outside the browser that converts is
32,556 CONVERT lines; tranches 1–3 (crypto/fs/AI, 18,547 lines) are
the tractable verified core, and the browser is a programme of its own.

## Subsystem summary (kernel/src/common)

| Subsystem | CONVERT | HOST-SHIM | KERNEL-ONLY | GENERATED / HTML |
|---|---|---|---|---|
| ai | 9 files / 5,964 | 6 / 3,542 | — | — |
| browser | 22 / 94,564 | 2 / 10,296 | — | prelude.js 3,232 HTML |
| bundle2 | — | 12 / 9,804 | — | — |
| console | — | — | 3 / 608 | — |
| crypto | 12 / 2,679 | 1 / 239 (rng) | — | — |
| desktop | — | 3 / 6,837 | — | icons 4,664 GEN |
| drivers | 6 / 5,578 | — | 12 / 10,426 | fonts 4,865 GEN |
| fs | 5 / 7,635 | 2 / 1,550 | — | — |
| graphics / install / login / scheduler / setup / syscall / testing / users | — | 8 / 4,771 | — | — |
| mm | 1 / 508 (heap, done) | — | 3 / 779 | — |
| net | 10 / 4,832 | 3 / 2,140 | 4 / 1,407 (NIC drivers) | brotli_dict 2,164 GEN |
| ota | — | 1 / 627 | — | — |
| platform | 3 / 3,091 | 8 / 11,371 | — | fixtures/i18n_table 428 GEN |
| process | — | — | 3 / 888 | — |
| storage | — | — | 7 / 2,599 | — |
| tls | 2 / 1,996 | 1 / 1,373 | — | roots/test_ca 2,597 GEN |

Plus, outside `common/`: `kernel/src/main.rs` + `arch/` + `panic.rs` +
build files + `vendor/f64-bsp` are KERNEL-ONLY (with `shared/bootinfo.rs`
and all of `bootloader/`); `shared/` types CONVERT.

## Method note

Classification was done file-by-file from each file's own header/doc
comment plus signal checks (`asm!`, volatile/MMIO, port I/O, `static
mut`, socket/file/framebuffer reach), with explicit per-file overrides
for the judgement calls above; the TSV rationale records the reason per
file. Counts are mechanical (`find`/`wc -l`); classes are judgement —
reclassify in the TSV and the totals above should be regenerated from
it, not hand-edited.
