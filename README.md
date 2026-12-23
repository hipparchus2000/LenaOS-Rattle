# LenaOS-Rattle

**[LenaOS Team showcase — everything playable in the browser](https://hipparchus2000.github.io/)**

**Support LenaOS Team:** [Ko-fi — one-off £1](https://ko-fi.com/lenaosteam) · [Patreon — £5, £15 or £100 a month](https://www.patreon.com/c/LenaOSTeam)

LenaOS as **userspace within Unix/Linux** — a Hurd-style set of
cooperating LenaOS servers running on a Unix/Linux host, with its
browser, desktop and local inference engine, written in Anthropic
Rattle by LLMs — originally Kimi and Claude, more recently Muse.
This is not a bootable kernel: Unix/Linux provides processes, drivers,
network and filesystems, and LenaOS provides the personality on top.
(Bootable LenaOS itself is
[hipparchus2000/LenaOS](https://github.com/hipparchus2000/LenaOS).)

A lean desktop with built-in inference engines — a low attack
surface for local embedded intelligence. This is the Rattle translation of
LenaOS for userspace within Unix/Linux: same system, verified
component by component.

> **Status (19 Dec 2026): userspace within Unix/Linux — verified core
> first.** Real LenaOS components translated to Rattle with contracts
> and proofs, differential-tested against the Rust originals, slice by
> slice: toolchain spike, locale catalogue, TLSF allocator, FAT read
> path, accessibility state machine, supervisor, and the crypto
> tranche. The full conversion inventory is
> `docs/CONVERSION-INVENTORY.md` (179,670 convertible lines).

Jeff Davies, started 19 December 2026. Parallel stream: this project does
not modify LenaOS itself. Findings (bugs found by contracts) are reported
back as LenaOS issues.

## Why userspace within Unix/Linux, not a kernel

Rattle today supports only x86-64 Linux userspace: no freestanding target,
no ARM/Pi target, no inline assembly. Anthropic's README lists kernel
development as an open question. So LenaOS/Rattle is specified as
userspace within Unix/Linux (Jeff, 19 Dec 2026): Hurd-style LenaOS
servers on a Unix/Linux substrate. A bootable LenaOS/Rattle kernel
would need a compiler fork first — a separate later decision.

The conversion translates real LenaOS components to Rattle with contracts and
proofs, differential-tested against the Rust originals:

- Slice 0 — toolchain spike (see `slice0-toolchain-spike/`)
- Slice 1 — locale catalogue lookup + fallback
- Slice 2 — TLSF allocator core (the OOM-fix allocator)
- Slice 3 — FAT parser / storage read path
- Slice 4 — accessibility listen/wake-word state machine

Each slice: Rust-dialect translation first (memory safety), contracts added
one property at a time, differential tests on shared vectors, proof status
reported honestly (proved / unproved / holes). An unproved build is never
presented as verified.

## The point: proofs, portability and a testbed

Running LenaOS on top of Linux is not, by itself, the destination —
Linux already provides a perfectly good kernel. The point of doing it
this way is what the userspace shape buys while the verified core is
built:

- **Proofs where they matter most.** The parts translated first are
  the policy-bearing core: the TLSF allocator, the FAT parser, the
  accessibility listen gate, the supervisor's capability grants,
  locale lookup and the crypto tranche. These are exactly the places
  where a property should hold for *every* input, not just the ones a
  test happened to try — allocations never overlap, a malformed disk
  image is rejected rather than trusted, the microphone captures only
  in the states the user switched on, an app can never be granted
  another app's folder. Rattle contracts state those properties and
  the proof checker discharges them. Anything the contracts or the
  differential tests surface feeds straight back into LenaOS itself;
  the FAT long-filename ordering issue found during translation is
  the first example of the parallel stream paying rent.
- **Portability of the verified core.** Userspace forces a clean
  split: 179,670 of LenaOS's 217,915 Rust lines are convertible core,
  while arch, drivers and boot code stay in LenaOS. The core talks to
  its host through narrow capability-checked IPC, so the host shim is
  thin and replaceable. That same verified core can run today under
  WSL2, on a Pi or in a VM, as a full-screen kiosk session — and,
  when a freestanding Rattle target exists (upstream or a fork), it
  carries back to bare metal without being rewritten. The HTML apps
  do not change at any point in that journey.
- **A fast testbed.** On Linux the whole system can be exercised
  without rebooting anything: differential tests against the Rust
  originals, fuzzing the parsers, killing servers to watch the
  supervisor restart them, soak runs, and measuring what proofs cost
  in build time and tokens. That de-risks the expensive decisions —
  a compiler fork, a bare-metal target — with evidence gathered
  cheaply first.

So LenaOS/Rattle is the lab bench and the verified core, growing
slice by slice; bootable LenaOS remains the appliance. Each proved
component makes both stronger.

## Bootstrap machine

Rattle has no prebuilt binaries. Bootstrap needs x86-64 Linux, AVX2,
32 GiB RAM, 12 cores, 4-6 hours; running programs wants 16 GiB.
Slice 0 is scaffolded and ready to run on a >=32 GiB machine — Jeff's PC
or a rented VM for bootstrap day.

## Status

19 Dec 2026: repo created by Jeff, scaffold pushed, slice 0 ready.
19 Dec 2026: all four phase-1 components translated as-is (locale
catalogue, TLSF allocator, FAT read path, accessibility state machine)
with contracts stated where clear and differential test vectors.
UNVERIFIED: nothing compiled or proved yet — compile/proof pending a
>=32 GiB bootstrap machine, per Jeff's direction to translate first.

Plan: `docs/PLAN.md`. Licence: MIT, matching LenaOS.

19 Dec 2026 (later): full userspace conversion started. Inventory of
the whole Rust core in `docs/CONVERSION-INVENTORY.md` (179,670
convertible lines of 217,915 Rust; browser engines are 94,564 of
them). Contract vocabulary for the four phase-1 components and the
supervisor transcribed to AnTT with `specs/Lib.antt` definitions —
see `docs/CONTRACT-FIXES.md`; unverified until the next VM session,
which we will not book until the offline prep is confident. Next
tranche converted: sha256, blake2s, chacha20-poly1305, ai-math
(957 source lines, 62 differential vectors), all UNVERIFIED.

19 Dec 2026 (evening): README/comments amended at Jeff's direction
to specify **userspace within Unix/Linux** throughout. Conversion
continues offline; no server session until the offline prep is
confident.

Conversion continued 19 Dec 2026 (evening, offline): sha1,
sha384/sha512, hkdf and aes components added under `components/`
(all UNVERIFIED, differential vectors cross-checked in Python).
Note: LenaOS `crypto/aes` is a labelled placeholder stub, not real
AES-GCM — translated verbatim with warnings; a real AES-GCM is
separate work to commission.

20 Dec 2026 (offline): bignum, rsa, x25519 and ecdsa components
added — completing the crypto tranche except TLS x509/server and
shared types. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (bignum 22/22, rsa 24/24).
Findings pinned in component READMEs/tests: RSA-PSS rejects valid
signatures when modulus bit length ≡ 1 (mod 8) and panics on
oversized salt/small keys; ECDSA verify underflows on digests
shorter than curve order (e.g. SHA-512 on P-521). Superseded
old-layout files removed from the repo this push.

20 Dec 2026 (offline, later): tranche 1 completed — x509,
tls-server and shared-types added; filesystem formats started
with ext2 and initrd. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests (x509 40/40, tls-server
54/54 incl. a real openssl s_client handshake, shared-types
12/12, ext2 34/34, initrd 15/15). Findings pinned in component
READMEs/tests, fixes are Jeff's call: x509 intermediate
EKU/pathLen/keyUsage unenforced and malformed EKU treated as
unrestricted; TLS server ignores KeyUpdate update_requested
and encrypt_app has no phase guard; ext2 mount reads the
group-descriptor table in wrong units so spec-correct images
mount but cannot be read; initrd fs_read past EOF panics.
Next filesystem pieces: fat32 write, ext4 read, exfat read,
then writes.

20 Dec 2026 (offline, later still): filesystem tranche 2 —
fat32-write, ext4-read and exfat-read added, complementing
fat-read-path/ext2/initrd. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (fat32-write
51/51, ext4-read 37/37, exfat-read 53/53; re-run at
reconciliation). ext4 does NOT share ext2's group-descriptor
unit bug (byte-granular reads; real mkfs.ext4 images mount
and read). Findings pinned in component READMEs/tests, fixes
are Jeff's call: fat32 write_file over a directory converts
it to a file orphaning contents, allocation trusts FAT size
not disk size (leaks on error), LFN alias/stale-entry cases,
fs_write sparse gaps not zeroed; note this LenaOS source
already has the LFN assembly order fixed, diverging from
fat-read-path's pinned ".htmlhello". ext4 fs_read_metadata
panics on 128-byte inodes, no read checksums verified.
exfat verifies no checksums at all, trait fs_read ignores
NoFatChain, absurd bitmap/upcase length aborts the process.
Local-only: this and the previous tranche are unpushed
(remote main still 55afc246; push approval expired, awaiting
Jeff). Next filesystem pieces: ext4 write, exfat write.

20 Dec 2026 (offline, filesystem tranche 3 — writes complete):
ext4-write and exfat-write added, complementing ext4-read and
exfat-read; with fat32-write/ext2/initrd that completes the
filesystem-formats tranche (inventory tranche 2) apart from the
fs VFS/boot-disk glue, which is integration work (tranche 8).
All UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (ext4-write 49/49,
exfat-write 61/61). ext4 writes were also cross-checked on real
mkfs.ext4 images (4K/2K/1K blocks, 128-byte inodes): basic ops,
300 root files and htree insert/split all e2fsck-clean and
debugfs-readable. No mkfs.exfat/fsck.exfat on this machine, so
exfat-write is verified against a spec-shaped synthetic image
plus an independent parser in its test. Findings pinned in
component READMEs/tests, fixes are Jeff's call: ext4 deleting a
fast symlink hangs forever (target bytes read as indirect
pointers), allocating into lazy-init (BLOCK/INODE_UNINIT)
groups never clears bg_flags (33 MiB write on a fresh 64 MiB
image fails e2fsck), any failed op leaves the superblock
"not clean with errors" until the next success or sync() —
and sync() marks clean unconditionally, even after a
mid-commit IoError. exfat SetChecksum is maintained correctly
on write, but NameHash is over raw rather than up-cased units
(wrong for lowercase names), AllocationPossible is left clear
on allocated files, directory DataLength is written 0 and
never maintained, and the boot sector is never written
(PercentInUse/VolumeDirty stale); rename strips NoFatChain
without building a FAT chain, making the renamed file
unreadable, and delete/overwrite of a contiguous file leaks
all but its first cluster. Local-only: this and the previous
two tranches are unpushed (remote main still 55afc246; push
approval expired, awaiting Jeff). Next in the conversion
inventory: tranche 3, AI math/inference remainder — ai-math
is done; dequant, gguf, matmul, tokenizer, transformer,
piper and whisper remain (5,964-line tranche), then the
browser engines (tranche 4, 94,564 lines, a programme of its
own).

20 Dec 2026 (offline, AI tranche 3 complete): gguf,
tokenizer, dequant, matmul, transformer, piper and whisper
added, completing the AI math/inference tranche (inventory
tranche 3, 5,964 lines incl. ai-math done earlier; sources
read from `~/workspace/lenaos-beta101/slice6-docs`, 5,837
lines this tranche) apart from ai orchestration/stream glue,
which is integration work (tranche 8). All UNVERIFIED as
Rattle; bodies verified by stripped-Rust differential tests
re-run at reconciliation (gguf 172/172, tokenizer 61/61,
dequant 32/32, matmul 26/26, transformer 79/79, piper
82/82, whisper 97/97 — 549 checks). Matmul's 12 unsafe
sites are safe lane emulations, bit-identical summation
order per arch (SSE2/NEON/scalar still differ from each
other by rounding, as in the source); no `unsafe` remains
in the seven components. Host edges (stream paging, audio,
fs, clock, watchdog, lazy_static model caches) are
documented boundaries/explicit state; dependency helpers
are duplicated verbatim and marked, so each component
compiles standalone stripped. Findings pinned in component
READMEs/tests, fixes are Jeff's call: transformer sample()
has no NaN/inf guard (one NaN logit silently samples a
fixed token) and panics on empty logits with temp>0; gguf
accepts alignment 7 and u64::MAX, get_u32 truncates;
tokenizer merged bytes need not equal left++right, pub
merges always empty; dequant known-but-unimplemented ggml
types fail at first use not load, too-short xsums panics;
matmul gemv_batch wrapping length arithmetic can hang,
read_f32_tensor dims wrap then panic; piper phoneme-map
needs exact spacing else silent fallback, sample_rate 0
panics in synthesise, resblock_kernel metadata ignored;
whisper huge logit above eos poisons log-sum-exp and
garbles the transcript, mel_bins=0 divides by zero, WAV
parser is very permissive. Local-only: this and the
previous three tranches are unpushed (remote main still
55afc246; push approval expired, awaiting Jeff). Next in
the conversion inventory: tranche 4, the browser engines
(94,564 lines, a programme of its own) — 4a document
engines (html/css/layout/regex, 42,727), 4b JS+WASM
(32,487), 4c media codecs (19,350), 4d other pure engines
(8,669).

20 Dec 2026 (offline, browser tranche 4a slice 1 — document
engines except layout): regex, html and css added, the first
slice of inventory tranche 4 (browser engines, 94,564 lines);
sources read from `~/workspace/lenaos-beta101/slice6-docs`
(regex 954, html 2,378, css 4,356 — 7,688 lines). All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (regex 296/296,
html 149/149, css 166/166 — 611 checks). No `unsafe` in the
three components (the word in css is the CSS alignment
keyword). CSS grid translated as-is at its 91.5% state, gaps
pinned, not improved toward Chrome. Host edges (BrowserError,
Image, reduced DOM types for css, spin::Mutex, vesa font
metrics) are documented boundaries/duplicated verbatim and
marked, so each component compiles standalone stripped.
Findings pinned in component READMEs/tests, fixes are Jeff's
call: html unterminated start tag (`<div`, `<`) hangs forever
at EOF, no depth/size caps (recursive walk/serialize/clone),
selector `[href="x]` panics, parse never returns Err, stray
`<` swallows text, `foreignObject` lowercasing makes the SVG
integration-point switch unreachable; css parser never errors,
no inheritance in this file, custom-property `var(--MyVar)`
unresolvable (names lowercased at parse, lookup
case-sensitive), `@layer`/`@container`/`@scope` skipped
whole, media `rem` broken, panics on hand-built empty
Selector, `clamp()` min>max and `Color::parse("#éx")`; regex
`Match.groups[0]` always None, budget poisoning (sticky `a*`
fails at 199,998 a's), MAX_STATES truncation, count-major
repeat captures, no recursion-depth limit (200k-char literal
pattern stack-overflows), lenient syntax vs JS. Local-only:
this and the previous four tranches are unpushed (remote
main still 55afc246; push approval expired, awaiting Jeff).
Next in the conversion inventory: layout (35,048 lines) —
a later programme of slices on its own, completing 4a
document engines (42,727), then 4b JS+WASM (32,487), 4c
media codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 2 — layout
programme slice 1): layout component added, the first slice
of the 35,048-line layout engine (source lines 1–6398:
types/styles, layout-tree build, counters/content, table
fixup, style computation and value parsing; slice map in
`components/layout/README.md`, next slice starts at line
6399). All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests re-run at reconciliation
(layout 104/104). `layout()` builds the styled tree but
computes no geometry yet — `calculate_layout` and nine
other later-line functions/types are marked minimal stubs
(D3), replaced verbatim as their slices land. The css
component is duplicated verbatim as a marked boundary
module so the cascade behaves exactly as translated.
Findings pinned in component README/tests, fixes are
Jeff's call: `round_f32`/`rem_euclid_f32` edge rounding,
`parse_angle("100grad")` = 0 (grad shadowed by rad),
quirks-mode substring logic, overflow propagation erasing
body scroll, `caption-side:bottom` not inherited,
`counter-reset` with `none` discarding the whole list,
`cjk-decimal` at i32::MIN panicking, `::after` boxes
tagged `"::before"`, `hidden="false"` still hiding,
`width="10em"` → `"10empx"`, UA input-type
case-sensitivity. Local-only: this and the previous five
tranches are unpushed (remote main still 55afc246; push
approval expired, awaiting Jeff). Next: layout slice 2
from source line 6399 (measurement + intrinsic sizing),
completing 4a document engines (42,727) over the layout
programme, then 4b JS+WASM (32,487), 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 3 — layout
programme slice 2): layout lines 6399–9664 added
(measurement + intrinsic sizing: `measure_text_width`,
monospace/Ahem detection, font factors, `sizing_keyword`,
image/svg/control intrinsic sizes, clamps, natural/
min-content widths; slice map in
`components/layout/README.md`, next slice starts at line
9665, core dispatch 9665–12775). The five slice-1 stubs
whose real bodies landed (`is_ahem_family`,
`font_normal_lh_factor`, `SizingKw`/`sizing_keyword`,
`is_whitespace_text`, `is_math_tag`) were deleted and
replaced verbatim; 17 new later-line stubs are marked
(D3), including grid/table intrinsic widths and natural
heights at 0 and `grid_tracks_named` parsing nothing, so
auto-repeat snapping is inert. Font metrics are a marked
boundary stub (0.525em per char, Arabic unshaped), so
measurement vectors pin arithmetic, not real glyph
advances. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests re-run at reconciliation
(layout 160/160, up from 104/104). `layout()` still
computes no geometry — `calculate_layout` remains a stub.
CSS grid translated as-is at its 91.5% state, gaps pinned,
not improved toward Chrome. Findings pinned in component
README/tests, fixes are Jeff's call: only the first font
family counts for monospace/Ahem, `sizing_keyword` accepts
`fit-content()` as `Some("")` and non-standard
`stretch(<limit>)`, negative intrinsic image width passes
through, bare canvas always ratio 2, broken `img` 0 wide,
`collapse_ws` preserves NBSP, `is_math_tag` omits MathML
token elements, `mroot` ignores its index, scrollbar
thickness only for `overflow:scroll`. Local-only: this and
the previous six tranches are unpushed (remote main still
55afc246; push approval expired, awaiting Jeff). Next:
layout slice 3 from source line 9665 (core dispatch),
then the remaining layout slices, completing 4a document
engines (42,727) over the layout programme, then 4b
JS+WASM (32,487), 4c media codecs (19,350), 4d other pure
engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 4 — layout
programme slice 3): layout lines 9665–12775 added (core
dispatch: `computed_overflow`, overflow/scroll extents,
`calculate_layout`, abspos/fixed placement,
`fix_safe_static_positions`; slice map in
`components/layout/README.md`, next slice starts at line
12776, block + inline layout 12776–14763). The three
stubs whose real bodies landed (`computed_overflow`,
`calculate_layout`, `fix_safe_static_positions`) were
deleted and replaced verbatim; the zero-geometry check
was re-pinned (root now sized, in-flow children still
0×0). 18 new later-line stubs are marked (D3), including
every child formatting context (`layout_block_children`,
flex/grid/table/multicol/math/vertical — zero content
height, so in-flow children are not positioned/sized and
auto heights collapse to extras), `first_baseline`,
`flex_axes`, `parse_grid_line` (always Auto, so named
grid-line abspos placement is inert) and the grid/table
intrinsic widths and natural heights still at 0. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (layout
197/197, up from 160/160). CSS grid translated as-is at
its 91.5% state, gaps pinned, not improved toward
Chrome. Findings pinned in component README/tests, fixes
are Jeff's call: aspect-ratio transfer does not shrink a
block-fill auto width, auto root margins evaluate to 0
(root never centred), contain-intrinsic-size height
applies while width still fills, `overflow:scroll`
gutters fold into padding and scroll extents report the
scrollport, `estimate_overflow_rect` depth-caps at 24
and declines grid/table/multicol/text/float shapes,
`template_pct_frac` sums every `%` in the raw template.
Local-only: this and the previous seven tranches are
unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: layout slice 4 from
source line 12776 (block + inline layout), then the
remaining layout slices, completing 4a document engines
(42,727) over the layout programme, then 4b JS+WASM
(32,487), 4c media codecs (19,350), 4d other pure
engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 5 — layout
programme slice 4): layout lines 12776–14763 added
(block + inline layout incl. vertical writing modes:
`layout_block_children`, floats/clearance, auto margins,
`layout_vertical_block`/`layout_vertical_inline_run`;
slice map in `components/layout/README.md`, next slice
starts at line 14764, multi-column 14764–16253). The two
stubs whose real bodies landed (`layout_block_children`,
`layout_vertical_block`) were deleted and replaced
verbatim; stub-labelled checks re-pinned (in-flow block
geometry real, abspos/fixed coordinates parent-relative,
fixed reached without a positioned ancestor). 9 new
later-line stubs are marked (D3), the big one
`layout_inline_run` (16695, zero height — horizontal
inline content contributes no height/geometry yet), plus
margin collapse-through helpers (own-margin only),
`is_self_collapsing`/`leading_clear`/`split_text_children`
and `flex_item_baseline_cross`; `establishes_bfc` remains
false, so floats are not contained by `overflow:hidden`
and there is no BFC float avoidance. Block stacking,
sibling margin collapsing, float packing/wrapping,
clearance, vertical-rl/lr progression and vertical
inline columns do compute. All UNVERIFIED as Rattle;
bodies verified by stripped-Rust differential tests
re-run at reconciliation (layout 228/228, up from
197/197). CSS grid translated as-is at its 91.5% state,
gaps pinned, not improved toward Chrome. No new source
finding pinned beyond stub-shaped behaviour (above);
findings remain in component README/tests, fixes are
Jeff's call. Local-only: this and the previous eight
tranches are unpushed (remote main still 55afc246; push
approval expired, awaiting Jeff). Next: layout slice 5
from source line 14764 (multi-column, also carrying the
margin-collapse/BFC helpers), then the remaining layout
slices, completing 4a document engines (42,727) over the
layout programme, then 4b JS+WASM (32,487), 4c media
codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 6 — layout
programme slice 5): layout lines 14764–16253 added
(multi-column layout: `Columnizer` fragmentation,
balancing, spanners, column rules; margin-collapse/BFC
helpers 15428–15807; `split_text_children`;
`sanitize_text_styles` 15954; inline-atom baseline/
ascent/vertical-align helpers; slice map in
`components/layout/README.md`, next slice starts at line
16254, inline fragmentation 16254–17536). The ten stubs
whose real bodies landed (`layout_multicol`,
`collapse_margins`, `establishes_bfc`,
`is_self_collapsing`, `leading_clear`,
`effective_margin_top`/`_bottom`,
`child_margin_top_estimate`, `split_text_children`,
`sanitize_text_styles`) were deleted and replaced
verbatim; stub-labelled checks re-pinned (BFC float
containment/avoidance, self-collapsing and
collapse-through margins real, root height includes
collapsed body margins, text split into word/space
atoms). 4 new later-line stubs are marked (D3):
`empty_inline_atom` (16673, false),
`first_baseline_mode` (17553), `last_baseline` (17658)
and `last_baseline_mode` (17662) — all None, so
inline-block atom baselines synthesise at the bottom
margin edge. Multicol fragmentation of block content
does compute; horizontal inline runs are still the
`layout_inline_run` stub (16695, zero height/geometry),
so text/inline-block content contributes no height or
geometry, including inside multicol. All UNVERIFIED as
Rattle; bodies verified by stripped-Rust differential
tests re-run at reconciliation (layout 267/267, up from
228/228). CSS grid translated as-is at its 91.5% state,
gaps pinned, not improved toward Chrome. Findings
pinned in component README/tests, fixes are Jeff's
call: multicol balance probe-down can shrink the
container far below the tallest unbreakable item
(two 50px avoid items in 3 columns → 17.71px container,
items overflowing), balance tolerance settles ~0.5
short for unbreakable items, fragment slicing caps at
end_col+257 and drops the rest of the box, column-gap
wider than the box clamps column width to 1px,
`contain:layout` does not establish a BFC, and
`sanitize_text_styles` does not reset grid/flex/break/
column-rule properties so text atoms carry them.
Local-only: this and the previous nine tranches are
unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: layout slice 6 from
source line 16254 (inline fragmentation), then the
remaining layout slices, completing 4a document
engines (42,727) over the layout programme, then 4b
JS+WASM (32,487), 4c media codecs (19,350), 4d other
pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 7 — layout
programme slice 6): layout lines 16254–17536 added
(inline fragmentation: `InlineFragment`,
`inline_expandable`, `collect_owner_items`/
`assign_owner_extras`, `empty_inline_atom`,
`layout_inline_run` — line breaking, alignment/justify,
float-shortened lines, vertical-align placement,
decorated-span fragments across lines; slice map in
`components/layout/README.md`, next slice starts at line
17537, flex layout 17537–21052). The four stubs whose
real bodies landed (`InlineFragment` type 16271,
`inline_expandable` 16378, `empty_inline_atom` 16673,
`layout_inline_run` 16695) were deleted and replaced
verbatim; stub-labelled checks re-pinned (horizontal
inline geometry/heights real, incl. text inside
multicol; root/scroll heights now include text lines).
No new later-line stubs; first/last-baseline stubs
(17544/17553/17658/17662) remain, so inline-block atom
baselines still synthesise at the bottom margin edge.
Font metrics and bidi atom ordering are marked boundary
stubs (0.525em per char; atom_class/visual_atom_order
over common ranges), so measurement/line-breaking
vectors pin arithmetic, not real glyph advances or
UAX#9 order. Horizontal inline content now computes;
flex/grid/table/math contexts remain stubs (children
not laid out). All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (layout 293/293, up from 267/267). CSS
grid translated as-is at its 91.5% state, gaps pinned,
not improved toward Chrome. Findings pinned in
component README/tests, fixes are Jeff's call:
word-spacing not implemented anywhere in layout,
::first-line font-size applies after measurement (atoms
keep pre-pseudo size while the line grows), trimmed
line-edge spaces keep content_width and stale placement,
multicol balancing slices text lines to a container far
below line height, negative-margin span owner width
includes the margin extent. Local-only: this and the
previous ten tranches are unpushed (remote main still
55afc246; push approval expired, awaiting Jeff). Next:
layout slice 7 from source line 17537 (flex layout),
then the remaining layout slices, completing 4a
document engines (42,727) over the layout programme,
then 4b JS+WASM (32,487), 4c media codecs (19,350), 4d
other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 8 — layout
programme slice 7): layout lines 17537–21052 added
(flex layout: `first_baseline`/`last_baseline` and mode
variants, `flex_item_baseline_cross`, `balance_partition`,
`flex_axes`, `layout_flex` — row/column/reverse, wrap,
grow/shrink/basis, order, gap, justify/align/
align-content, baseline alignment, anonymous text
items, vertical writing modes — `distribute`, and
`natural_height`/`_raw`/`_at_width`; slice map in
`components/layout/README.md`, next slice starts at line
21053, grid layout 21053–33602). The fifteen stubs whose
real bodies landed were deleted and replaced verbatim;
stub-labelled checks re-pinned (inline-block baselines
real, flex container in block flow, min-height margin
and overflow:auto gutter estimates now use real natural
heights). 2 new later-line stubs are marked (D3):
`grid_baseline_x` (22328, None — a grid item in a flex
line gets no baseline contribution) and
`lanes_natural_height` (30948, 0). Flex geometry and
first/last baselines now compute; grid/table/math
contexts remain stubs (children not laid out). All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (layout
334/334, up from 293/293). CSS grid translated as-is at
its 91.5% state, gaps pinned, not improved toward
Chrome. No new source finding pinned beyond stub-shaped
behaviour (above); findings remain in component
README/tests, fixes are Jeff's call. Local-only: this
and the previous eleven tranches are unpushed (remote
main still 55afc246; push approval expired, awaiting
Jeff). Next: layout slice 8 from source line 21053
(grid layout, split at a clean function boundary), then
the remaining layout slices, completing 4a document
engines (42,727) over the layout programme, then 4b
JS+WASM (32,487), 4c media codecs (19,350), 4d other
pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 9 — layout
programme slice 8): layout lines 21053–23844 added
(grid tracks/placement helpers, first part of the grid
programme 21053–33602: `Track`/`TrackKind`,
`grid_tracks_named` (repeat/auto-fill/auto-fit/minmax/
named lines), `grid-template-areas`, `LineSpec`,
`grid_shorthand_end`, `parse_grid_line`,
`resolve_grid_axis`, `grid_place` auto-flow placement,
grid/lanes align offsets, grid baselines,
`grid_intrinsic_width`, `grid_natural_height`,
`serialize_resolved_tracks`; slice map in
`components/layout/README.md`, next slice starts at line
23845, `layout_grid` itself). The twelve stubs whose
real bodies landed were deleted and replaced verbatim;
stub-labelled checks re-pinned (named `grid-column:main`
synthesises its end, bare-grid intrinsic width real).
11 new later-line stubs are marked (D3), all
lanes/subgrid helpers (`SubgridInherit`,
`lanes_intrinsic_width_inh` 0, `is_subgrid_template`
false, `inherited_tracks` None,
`subgrid_child_width`/`_height`/`_track_contributions`
None, etc.), so subgrid intrinsic sizing takes the
ordinary track path. Grid track parsing, placement,
intrinsic width and natural height now compute, but
`layout_grid` remains a stub: grid containers lay out
no children and auto heights collapse to extras;
table/math contexts remain stubs. All UNVERIFIED as
Rattle; bodies verified by stripped-Rust differential
tests re-run at reconciliation (layout 367/367, up from
334/334). CSS grid translated as-is at its 91.5% state,
gaps pinned, not improved toward Chrome. Findings
pinned in component README/tests, fixes are Jeff's
call: an invalid track token becomes a stretchable
auto track (declaration not dropped), `parse_grid_line`
treats non-integer tokens as line names (`1.5`, `a b`
keeps `b`, `span -1`), `named_line` for an unknown
name lands on the first implicit line past the explicit
grid. Local-only: this and the previous twelve tranches
are unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: layout slice 9 from
source line 23845 (`layout_grid`, split at a clean
function boundary), then the remaining layout slices,
completing 4a document engines (42,727) over the layout
programme, then 4b JS+WASM (32,487), 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 10 — layout
programme slice 9): layout lines 23845–27503 added
(`layout_grid` itself, landed whole at its clean function
boundary, 3,659 lines: track sizing fixed/fr/minmax/
percentage/auto-stretch/min-max-content/fit-content,
placement, item sizing/alignment incl. baseline, order,
margins, anonymous text items, content distribution,
abspos children, resolved-track serialisation; slice map
in `components/layout/README.md`, next slice starts at
line 27506, lanes/subgrid helpers). The `layout_grid`
stub was deleted and replaced verbatim; the
grid-container stub check was re-pinned real (20px row,
items laid out). 3 new later-line stubs are marked (D3):
`layout_grid_lanes` (31214, zero height — a grid-lanes
container lays out no children), `pass_subgrid_tracks`
(29858, no-op) and `axis_start_at_end` (29758, false),
joining the existing lanes/subgrid stubs, so subgrid
items take the ordinary track path. Grid geometry now
computes; lanes/subgrid/table/math contexts remain
stubs. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests re-run at reconciliation
(layout 400/400, up from 367/367). CSS grid translated
as-is at its 91.5% state, gaps pinned, not improved
toward Chrome. No new source finding pinned beyond
stub-shaped behaviour (above); findings remain in
component README/tests, fixes are Jeff's call.
Local-only: this and the previous thirteen tranches are
unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: layout slice 10 from
source line 27506 (lanes/subgrid helpers, split at a
clean function boundary), then the remaining layout
slices, completing 4a document engines (42,727) over the
layout programme, then 4b JS+WASM (32,487), 4c media
codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 11 — layout
programme slice 10): layout lines 27506–30785 added
(lane sizing/intrinsic + subgrid helpers, 3,280 lines:
`LaneMode`/`lane_mode`, `lanes_size_tracks`,
`lanes_template_invalid`, `lanes_running`,
`lanes_dense_opening`, `lanes_intrinsic_width_inh`,
subgrid template detection/disabling, span fallback,
axis insets/start-at-end, parent line names,
pass/make/inherited tracks, subgrid child width/height,
physical-axis test, track adjustment, line names, edge
insets, per-track contributions; slice map in
`components/layout/README.md`, next slice starts at line
30787, remaining lanes placement helpers +
`layout_grid_lanes`). The fifteen stubs whose real
bodies landed were deleted and replaced verbatim; the
subgrid stub check was re-pinned real (span-2 subgrid
inherits two 100px columns, items side by side). 4 new
later-line stubs are marked (D3):
`lanes_placement_order` (30812, no-op — track-reverse
inert), `lanes_fit_tolerance` (30834, font size —
explicit fit-tolerance inert),
`lanes_item_flow_estimate` (30906, natural size) and
`lanes_natural_height_inh` (30952, 0), joining the
existing lanes/table/math stubs. Subgrid geometry now
computes (cols/rows/both axes, offset spans, named
lines, nested, RTL, vertical writing, intrinsic
per-track contributions) and lanes intrinsic width
computes for fixed/minmax/repeat templates; grid-lanes
layout remains a stub (children not laid out, natural
height 0, row-lanes intrinsic width stub-shaped while
`lanes_is_row` is a stub), as do table/math contexts.
All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests re-run at reconciliation
(layout 435/435, up from 400/400). CSS grid translated
as-is at its 91.5% state, gaps pinned, not improved
toward Chrome. Finding pinned in component README/tests,
fix is Jeff's call: a track size after `subgrid`
(`subgrid 30px`) is accepted and ignored, the
declaration is not dropped. Local-only: this and the
previous fourteen tranches are unpushed (remote main
still 55afc246; push approval expired, awaiting Jeff).
Next: layout slice 11 from source line 30787 (remaining
lanes placement helpers + `layout_grid_lanes`, split at
a clean function boundary; grid programme ends 33602,
then table 33603–34837, math 34838–35048), completing
4a document engines (42,727) over the layout programme,
then 4b JS+WASM (32,487), 4c media codecs (19,350), 4d
other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 12 — layout
programme slice 11): layout lines 30787–33602 added
(remaining lanes placement helpers + `layout_grid_lanes`,
2,816 lines: `lanes_is_row`, `lanes_placement_order`,
`lanes_fit_tolerance`, `lanes_item_lane_contribution`,
`lanes_item_flow_estimate`, `lanes_natural_height`/`_inh`
and `layout_grid_lanes` — masonry placement,
fit-tolerance, dense packing, track/fill-reverse and row
lanes; slice map in `components/layout/README.md`, next
slice starts at line 33603, table layout). This completes
the grid programme (21053–33602). The eight stubs whose
real bodies landed were deleted and replaced verbatim;
stub-labelled checks re-pinned real (grid-lanes container
height one item, lanes intrinsic row/auto for the real
reasons). No new later-line stubs; the table/math stubs
remain. Grid-lanes geometry now computes; table/math
contexts remain stubs. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests re-run at
reconciliation (layout 464/464, up from 435/435). CSS grid
translated as-is at its 91.5% state, gaps pinned, not
improved toward Chrome. No new source finding pinned
beyond stub-shaped behaviour (fit-tolerance unparseable
falling back to 1em and negative clamping to 0 are pinned
in the checks); findings remain in component README/tests,
fixes are Jeff's call. Local-only: this and the previous
fifteen tranches are unpushed (remote main still
55afc246; push approval expired, awaiting Jeff). Next:
layout slice 12 from source line 33603 (table layout +
collapsing borders 33603–34837, then MathML layout
34838–35048), completing 4a document engines (42,727)
over the layout programme, then 4b JS+WASM (32,487), 4c
media codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4a slice 13 — layout
programme slice 12, complete): layout lines 33603–35048
added (table layout + collapsing borders 33603–34837,
MathML layout 34838–35044, `init()` 35045–35048:
`table_rows`/`span_attr`, rowspan-occupancy placement,
`table_cols`, border candidates/edge resolution/
collapsed grid/half-borders, `table_natural_width`/
`table_min_width`, `layout_table` — captions, sections,
col hints, fixed/auto column sizing, definite-height row
distribution, vertical-align, winning border segments,
visibility:collapse tracks — and `layout_math` —
mrow/mfrac/msup/msub/msubsup/msqrt/mroot/mtable; slice
map in `components/layout/README.md`). This completes
the layout programme (the whole 35,048-line file) and
tranche 4a document engines (42,727). The last four
stubs whose real bodies landed (`table_natural_width`
34040, `table_min_width` 34138, `layout_table` 34190,
`layout_math` 34842) were deleted and replaced verbatim
and the D3 stub block removed — no later-slice stubs
remain in the component; stub-labelled checks re-pinned
real (table container 200×26 in block flow,
`div{display:table}` natural width 92.4). All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (layout
501/501, up from 464/464). CSS grid translated as-is at
its 91.5% state, gaps pinned, not improved toward
Chrome. Findings pinned in component README/tests,
fixes are Jeff's call: `rowspan="0"` clamps to 1 (no
span-to-section-end), spans clamp at 512 (colspan=9999
→ 1044.8px table), `<colgroup span=N>` with no `<col>`
children gives no column hints in layout/natural width
(only `table_cols` expands it), caption + cell-less row
returns 0 height losing the caption, empty-table
natural width is one border-spacing, auto-layout shrink
stops at min-content and overflows the specified width,
baseline vertical-align does no multi-cell baseline
alignment; MathML is a recognisable approximation —
`mfrac` third child just stacks, `msubsup` natural
width counts both scripts side by side though layout
stacks them, `mroot` index overlaps the radical reserve,
`layout_math` ignores definite height. Local-only: this
and the previous sixteen tranches are unpushed (remote
main still 55afc246; push approval expired, awaiting
Jeff). Next in the conversion inventory: tranche 4b
JS+WASM (32,487: `js.rs` 29,545 + `wasm.rs` 2,942 in
the inventory — current source `js.rs` is 30,326 lines,
re-measure at slice planning; no first-slice boundary
recorded yet), then 4c media codecs (19,350), 4d other
pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 1 — WASM
complete, JS next): wasm component added whole, the first
slice of inventory tranche 4b (JS+WASM, 32,487); source
read from `~/workspace/lenaos-beta101/slice6-docs`
(`wasm.rs` 2,942 lines, inventory figure re-measured
exact; binary parser, spec-style type validator in
`load()`, fuel/depth-bounded interpreter, bulk memory/
table ops, trunc_sat). 38 components now under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (wasm 279/279, hand-encoded modules). No
`unsafe` in the component, no stubs remain — WASM landed
in one slice. `BrowserError` is duplicated verbatim as a
marked boundary and the JS bridge's `HostFn` callback /
imported globals are the host edges, so the component
compiles standalone stripped. Findings pinned in
component README/tests, fixes are Jeff's call:
`table.grow` operands reversed in exec (validator has
the spec order) and its declared table maximum ignored
(grow-by-2/fill-ref.func-1 grows by 1 filling index 2;
a max-8 table grows 4 to 104), negative active data/elem
segment offset panics `Runtime::new` instead of failing
instantiation, `table.get` on a null entry traps (spec:
returns null), active data/elem segments are not dropped
after instantiation so `memory.init`/`table.init` can
re-copy them, trailing bytes inside a section and a
nameless custom section are accepted, `i32.const`
accepts overlong 10-byte LEB, imported memories/tables
instantiate as empty (JS layer documented to LinkError
first), call arguments are padded/truncated/coerced and
host results unchecked, bulk memory/table operations
cost one fuel regardless of size, `Memory::new` silently
clamps to the 4096-page cap. Local-only: this and the
previous seventeen tranches are unpushed (remote main
still 55afc246; push approval expired, awaiting Jeff).
Next in the conversion inventory: the JS engine
completing 4b — `js.rs` re-measured at 30,326 lines in
the same slice6-docs checkout (inventory said 29,545),
to follow in slices like layout at clean impl/function
boundaries with marked stubs for later lines: core
types/Value/Scope/`JsContext` fields (1–2375),
`JsContext::new` and builtin registration (2376–4650),
promises/tokenizer/AST/parser (4651–7857, tokenizer at
5232, parser at 6062), evaluator core (7858–10913 and
10914–15499), native builtins (15500–19599), DOM and
WASM bridge (19600–23939), then web-API/native tail
(23940–30326), each split further at function boundaries
as needed; then 4c media codecs (19,350), 4d other pure
engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 2 — JS
programme slice 1): js component added, the first slice
of the 30,326-line JS engine (source lines 1–2375: core
types, `Value` conversions/equality, `Scope`, state
types, float helpers, `JsContext` fields with no impl
yet, `GraphNode`; slice map in `components/js/README.md`,
next slice starts at line 2376, `impl JsContext` /
builtin registration 2376–4650). 39 components now under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (js 131/131). Five later-line stubs are
marked (D3): `Pattern`/`Statement`/`Expr` AST types and
`date_to_string`/`typed_values` (both return empty, so
Date/typed-array `to_string` is stub-shaped `""`); host
edges (html DOM, regex, image, websocket, principal,
wasm handles, spin::Mutex, BrowserError) are documented
boundaries/reduced types, so the component compiles
standalone stripped. No `unsafe` in the slice. Findings
pinned in component README/tests, fixes are Jeff's call:
`round_js` is wrong for every negative non-integer
(-2.6 → -2, JS -3), `fmt_number` never uses exponent
form (1e21, 1e-7 print in full), `"0x"`/`"0b"`/`"0o"`
parse as 0 and `"infinity"` in any case is Infinity,
`to_number` of any array is NaN, `ln_approx(0)` is NaN,
`sqrt_approx` does not converge at extreme magnitudes
(sqrt(1e300) ≈ 9.1e287), `pow_approx(-0, 3)` loses the
sign, user functions stringify as `[native code]`,
Style/ClassList/Dataset/Collection DOM wrappers as
`[object Object]`, `is_private_name` is ASCII-only, and
the source module doc is stale (WASM/`var`/`==` claims
the code has outgrown). Local-only: this and the
previous eighteen tranches are unpushed (remote main
still 55afc246; push approval expired, awaiting Jeff).
Next: JS slice 2 from source line 2376, then the
remaining JS slices completing 4b, then 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 3 — JS
programme slice 2): js component extended with source
lines 2376-4648, the whole first `impl JsContext` block
(`new`/`with_dom`, tick watchdog, builtin registration
with prelude.js copied verbatim for the `include_str!`,
error construction, eval/run shells, define/get/set and
scopes, release_scope/cycle sweep/teardown, log/random,
hoisting; slice map in `components/js/README.md`, next
slice starts at line 4651, promises/tokenizer/AST/
parser). 39 components still under `components/`. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests re-run at reconciliation (js
176/176: 131 slice-1 + 45 new). Later-line stubs are
marked (D3): AST shapes (Statement only the variants
hoisting matches, Expr empty), tokenizer/parser (empty
input parses, anything else JsError — so the prelude
eval logs an error and no script runs yet),
has_use_strict/pattern_names inert, empty url/storage/
history/LenaOS objects, no typed-array globals,
prototype method kinds 0, 38 native handlers returning
Undefined, drain/eval_statement/call_function inert and
bare window/document wrapper caches; host edges
(principal_for_url, actor/write-caller, hanglog, timer
clock, en-GB locale, plus slice 1's DOM/regex/image/
websocket/wasm/spin/BrowserError) are documented
boundaries, so the component compiles standalone
stripped. No `unsafe` in the slice. Findings pinned in
component README/tests, fixes are Jeff's call:
Promise/Map/Set/XMLHttpRequest/URLSearchParams/
TextEncoder/TextDecoder globals are plain objects, not
callable constructors, PointerEvent is registered twice
and silently overwritten (kind 28 -> 87), sloppy
assignment to a new name defines it in the current
scope not the global, `random`'s seed is fixed so every
context's Math.random sequence is identical, kind
aliases (clearImmediate = clearInterval, scrollBy =
scrollTo, close/focus/blur, Number toLocaleString =
toString), dom_exception keeps the colon on an empty
message, screen is fixed 1024x768, teardown empties
the graph but keeps the shell fields, and a failed
prelude eval logs a multi-KB Debug dump. Local-only:
this and the previous nineteen tranches are unpushed
(remote main still 55afc246; push approval expired,
awaiting Jeff). Next: JS slice 3 from source line 4651
(promises/tokenizer/AST/parser 4651-7857), then the
remaining JS slices completing 4b, then 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 4 — JS
programme slice 3): js component extended with source
lines 4651-7856 (promises/microtasks/async resumption,
websocket polling, timers, tokenizer, full AST, parser;
7857 is the evaluator impl's doc comment, the next
boundary; slice map in `components/js/README.md`). Scripts
now tokenize and parse for real — the whole prelude.js
parses as one IIFE statement (26,091 tokens) — but the
evaluator and native handlers are still marked stubs, so
nothing runs yet and the prelude eval defines nothing. 39
components still under `components/`. All UNVERIFIED as
Rattle; bodies verified by stripped-Rust differential
tests re-run at reconciliation (js 213/213: 131 slice-1 +
45 slice-2 + 37 new). Later-line stubs are marked (D3):
pattern_names inert, empty url/storage/history/LenaOS
objects, no typed-array globals, prototype method kinds
0, 40 native handlers returning Undefined, eval_statement/
call_function/call_value/get_member/make_event/fire_at_node/
deliver_mutations inert and bare window/document wrapper
caches, values_same_object/origin_of/make_array_buffer/
make_blob empty-shaped; host edges (principal_for_url,
actor/write-caller, hanglog, timer clock incl. ticks,
en-GB locale, WsMessage duplicated with inert
poll_message, plus slice 1's DOM/regex/image/websocket/
wasm/spin/BrowserError) are documented boundaries, so the
component compiles standalone stripped. No `unsafe` in
the slice. Findings pinned in component README/tests,
fixes are Jeff's call: a foreign thenable is not adopted
(fulfils as a plain value), settle queues finallys before
then handlers, the microtask drain budget discards the
tripping microtask, no ASI restricted productions
(return-newline-x returns x), `-a**b` and `a??b||c` parse,
classic-script import/export misparse as identifier
expressions, `010` is decimal and `1_000`/`123n` split
into number + identifier, `1.2.3` is swallowed to 0, a
lone surrogate escape is dropped, unterminated strings/
comments end silently, and `of` is a hard keyword while
class/async/import/export are plain identifiers.
Local-only: this and the previous twenty tranches are
unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: JS slice 4 from source
line 7857/7858 (evaluator core 7858-10913), then the
remaining JS slices completing 4b, then 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 5 — JS
programme slice 4): js component extended with source
lines 7857-10913 (evaluator core first part: eval_while/
eval_statement/eval_expr/eval_binary/instanceof/
call_value/call_function/eval_class/eval_new, generators,
modules, Proxy/Reflect helpers, own/enumerable keys,
private fields, construction; 10914 spread/destructuring
impl is the next boundary; slice map in
`components/js/README.md`). Scripts now run for real —
arithmetic, control flow, closures, classes, try/catch,
template literals, modules — but member/index access,
parameter/pattern binding and argument evaluation are
still marked stubs for the next slice, so o.a is
undefined, parameters bind nothing, call arguments are
not evaluated, relational operators use the
compare_values stub (1<2 false, 1<=2/2>=1 true), and the
prelude IIFE runs but fails early ('name is not defined',
multi-KB Debug dump logged), defining nothing; global
count stays 268. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (js 244/244: 131 slice-1 + 45 slice-2 +
37 slice-3 + 31 new; three stub-shaped pins honestly
re-pinned). Later-line stubs are marked (D3):
pattern_names inert, empty url/storage/history/LenaOS
objects, no typed-array globals, prototype method kinds
0, 43 native handlers returning Undefined (recount: 41
stood before, earlier entries said 40; slice 4 adds
native_iterator_method/native_text_codec),
get_member/make_event/fire_at_node/deliver_mutations
inert and bare window/document wrapper caches,
values_same_object/origin_of/make_array_buffer/make_blob
empty-shaped, plus the evaluator's later-slice helpers
(bind_pattern/bind_params/eval_args/iterable_or_throw/
rest_object/lookup_proto, set_member/get_index/set_index/
delete_member/delete_index/element_wrapper/with_element/
doc_content_type/dom_window_get, new_map/new_set/
map_set/set_add/make_regexp(-value)/http_request/new_xhr,
class_list/collection/dataset/namespace helpers, and
free compare_values/pattern_from_expr/function_length/
describe_own_property/attr_for/current_attrs/arg_str/
make_generator/gen_result/search_params_object/
parse_url_parts); host edges (principal_for_url,
actor/write-caller, hanglog, timer clock incl. ticks,
en-GB locale, WsMessage duplicated with inert
poll_message, resolve_url identity, Response status/body,
Element tag/attributes, plus slice 1's DOM/regex/image/
websocket/wasm/spin/BrowserError) are documented
boundaries, so the component compiles standalone
stripped. No `unsafe` in the slice. Findings pinned in
component README/tests, fixes are Jeff's call: []+[] and
[1]+[2] are NaN (+ stringifies only when an operand is
already a String), primitive 'x' instanceof String and
5 instanceof Number are true (name/shape-based
instanceof), switch completion value is undefined,
own_keys are BTreeMap-sorted not insertion-ordered, and
classic import/export throw ReferenceError at eval.
Local-only: this and the previous twenty-one tranches are
unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: JS slice 5 from source
line 10914 (evaluator core second part 10914-15499:
spread/destructuring, member/index access, DOM wrappers/
events), then the remaining JS slices completing 4b,
then 4c media codecs (19,350), 4d other pure engines
(8,669).

20 Dec 2026 (offline, browser tranche 4b slice 6 — JS
programme slice 5): js component extended with source
lines 10914-14181 (spread/destructuring, pattern/
parameter binding, argument evaluation, pattern_names/
function_length/pattern_from_expr/compare_values,
member/index access, DOM wrappers, dom_element_get/set,
dom_document_get, iframe documents, window_named; 14182,
the dom_window_get doc comment, is the next boundary;
slice map in `components/js/README.md`). Member/index
access, destructuring, parameters and arguments are real
now, so the prelude IIFE runs to completion and defines
its globals (count 268 -> 300; it overwrites
URL.createObjectURL with an anonymous JS function and
adds navigator.serviceWorker), even though all 50 native
handlers still return Undefined and window/style/
collection synthesis is still stubbed, so
Math.floor(1.5)/Object.keys/[].push are undefined and
window.Math is not Math. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (js 267/267: 131 slice-1 + 45 slice-2 +
37 slice-3 + 31 slice-4 + 23 new; stub-shaped pins
honestly re-pinned as member access/binding/arguments
became real). Later-line stubs are marked (D3): empty
url/storage/history/LenaOS objects, no typed-array
globals, prototype method kinds 0, 50 native handlers
returning Undefined (slice 5 adds native_post_message/
native_symbol_method/native_regexp_method/
native_function_method/native_promise_noop/
native_symbol_iterator/native_text_node_method),
make_event/fire_at_node/deliver_mutations inert,
values_same_object/origin_of/make_array_buffer/make_blob
empty-shaped, plus dom_window_get (next boundary),
style/computed-style/inline-handler helpers, new_map/
new_set/map_set/set_add/make_regexp(-value)/
http_request/new_xhr, builtin_object_get, collection/
dataset/classList/text-node/mutation helpers, and free
describe_own_property/attr_for/current_attrs/arg_str/
make_generator/gen_result/search_params_object/
parse_url_parts/child_path/parent_path/css_prop_name/
split_parent_index/make_named_node_map/custom_subtree/
percent_decode_str/b64_decode/typed_set; host edges
(principal_for_url, actor/write-caller, hanglog, timer
clock incl. ticks, en-GB locale, WsMessage duplicated
with inert poll_message, resolve_url identity, Response
status/body, reduced html Document/Element/Node with no
parser, layout always failing, inert cookies, empty
storage_partition, plus slice 1's DOM/regex/image/
websocket/wasm/spin/BrowserError) are documented
boundaries, so the component compiles standalone
stripped. No `unsafe` in the slice. Findings pinned in
component README/tests, fixes are Jeff's call:
compare_values compares mixed types stringified
('10'<9 true, null<1 false) and NaN compares Equal
(NaN>=NaN true), ({}).__proto__ is null and
[1].__proto__ undefined, 'toString' not in {},
[] instanceof Object false, and DOM tagName is the
stored lowercase tag ("body", JS "BODY").
Local-only: this and the previous twenty-two tranches
are unpushed (remote main still 55afc246; push approval
expired, awaiting Jeff). Next: JS slice 6 from source
line 14182 (evaluator core second part remainder
14182-15499: dom_window_get, style/computed-style,
inline handlers, events, path/grid/css helpers), then
the remaining JS slices completing 4b, then 4c media
codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 7 — JS
programme slice 6): js component extended with source
lines 14182-17136 (dom_window_get/window synthesis and
named access, style/computed-style, inline handlers,
events/dispatch/bubbling, child/parent paths,
grid/serialize/css-prop helpers, and the native builtins
first part — eval, Function, console, Math, JSON,
Object, Array statics, Proxy, Reflect, global functions,
Promise instance methods, promise_all/race/any
internals; planned 14182-15499, ran on into native
builtins to native_any_reject; 17137, the Map/Set doc
comment, is the next boundary, new_map itself at 17139;
slice map in `components/js/README.md`). Window/style/
events and the first native builtins are real now, so
Math.floor/Object.keys/JSON.stringify work and
window.Math is Math; the prelude global count is 301.
But 42 native handlers still return Undefined and
collection/dataset/classList synthesis is still stubbed,
so [].push/Promise.resolve/parseInt are stub-shaped and
a Promise executor never runs. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (js 294/294: 131 slice-1 + 45 slice-2 +
37 slice-3 + 31 slice-4 + 23 slice-5 + 27 new;
stub-shaped pins honestly re-pinned as window/native
behaviour became real). Later-line stubs are marked
(D3): empty url/storage/history/LenaOS objects, no
typed-array globals, prototype method kinds 0, 42
native handlers returning Undefined (slice 6 adds
native_computed_style/native_event_method/
native_style_method, so event preventDefault and style
getPropertyValue are stub-shaped), parse_int_js/
parse_float_js NaN, deliver_mutations/make_response/
make_selection/queue_attribute_mutation inert/bare,
values_same_object/origin_of/make_array_buffer/make_blob
empty-shaped, plus new_map/new_set/map_set/set_add/
make_regexp(-value)/http_request/new_xhr,
builtin_object_get, collection/dataset/classList/
text-node/mutation helpers, and free attr_for/
current_attrs/make_generator/gen_result/
search_params_object/parse_url_parts/split_parent_index/
make_named_node_map/custom_subtree/percent_decode_str/
b64_decode/typed_set; host edges (principal_for_url,
actor/write-caller, hanglog, timer clock incl. ticks,
en-GB locale, WsMessage duplicated with inert
poll_message, resolve_url identity, Response
status/body, reduced html Document/Element/Node with no
parser, layout always failing, inert cookies, empty
storage_partition, slice 6's reduced CSS cascade —
computed_styles plus inline style attribute, no
stylesheet/selectors/specificity/var(), hex/integer-rgb
Color::parse only — plus slice 1's DOM/regex/image/
websocket/wasm/spin/BrowserError) are documented
boundaries, so the component compiles standalone
stripped. No `unsafe` in the slice. Findings pinned in
component README/tests, fixes are Jeff's call:
Math.round(-2.6) is -2 and Math.sign(-0) is +0;
JSON.parse ignores trailing garbage/trailing commas/
leading zeroes, mojibakes non-ASCII strings, and its
errors are uncatchable Browser(JsError) not SyntaxError;
JSON.stringify ignores toJSON/replacer/space;
Object.keys('ab') is [] and Object.assign(null, ...)
returns null; structuredClone(function) returns the
function; el.style does not read the inline style
attribute. Local-only: this and the previous
twenty-three tranches are unpushed (twenty-four in all;
remote main still 55afc246; push approval expired,
awaiting Jeff). Next: JS slice 7 from source line 17137
(native builtins remainder 17137-19599: Map/Set, RegExp,
XHR, Symbol, Promise statics, prototype methods), then
the remaining JS slices completing 4b, then 4c media
codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 8 — JS
programme slice 7): js component extended with source
lines 17137-19597 (native builtins remainder — Map/Set,
RegExp, http_request/Response/XHR, iterators/generators,
Symbol, Promise statics, parseInt/parseFloat, Object/
Function/Boolean/Number/String/Array prototype methods
and kind tables; the planned remainder ran to 19599 but
that line is the DOM native methods banner, so the slice
ends at native_array_method's close, 19598 blank; slice
map in `components/js/README.md`). Map/Set/RegExp/Symbol/
Promise statics and prototype methods are real now, so
[].push/Promise.resolve/parseInt work and a Promise
executor settles; the prelude global count stays 301.
But 29 native handlers still return Undefined and
collection/dataset/classList synthesis is still stubbed,
so DOM methods, encodeURIComponent/atob and new Error's
message are stub-shaped, and fetch/XHR reject at the
network boundary. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests re-run at
reconciliation (js 321/321: 131 slice-1 + 45 slice-2 +
37 slice-3 + 31 slice-4 + 23 slice-5 + 27 slice-6 + 27
new; stub-shaped pins honestly re-pinned as native
behaviour became real). Later-line stubs are marked
(D3): empty url/storage/history/LenaOS objects, no
typed-array globals, 29 native handlers returning
Undefined (event preventDefault and style
getPropertyValue still stub-shaped),
deliver_mutations/make_selection/queue_attribute_mutation
inert/bare, values_same_object/origin_of/
make_array_buffer/make_blob/make_typed/make_stream
empty/bare-shaped, plus builtin_object_get, collection/
dataset/classList/text-node/mutation helpers, and free
attr_for/current_attrs/search_params_object/
parse_url_parts/split_parent_index/make_named_node_map/
custom_subtree/percent_decode_str/b64_decode/typed_set;
host edges (principal_for_url, actor/write-caller,
hanglog, timer clock incl. ticks, en-GB locale, WsMessage
duplicated with inert poll_message, resolve_url identity,
reduced html Document/Element/Node with no parser, layout
always failing, inert cookies, empty storage_partition,
slice 6's reduced CSS cascade, slice 7's JsRegex
duplicated whole from components/regex, Principal
tier/request with allowing permission checks, and reduced
net/http/fs shapes so http_request always returns Err —
plus slice 1's DOM/image/websocket/wasm/spin/BrowserError)
are documented boundaries, so the component compiles
standalone stripped. No `unsafe` in the slice. Findings
pinned in component README/tests, fixes are Jeff's call:
Object.prototype.toString.call stringifies the receiver;
array callbacks ignore thisArg and visit holes; sort puts
null/undefined first; flat keeps holes; substring
negatives are from-the-end; string-pattern replace
stringifies a function replacement; Number.toString(radix)
drops fractions and accepts radix 37; parseInt('0b11')
is 0; Symbol().description is ""; new Set('abc') is
empty; a bound method's name is "bound " with length 0;
an exec result is not an Array; typeof Map is "object".
Local-only: this and the previous twenty-four tranches
are unpushed (twenty-five in all; remote main still
55afc246; push approval expired, awaiting Jeff). Next:
JS slice 8 from source line 19599 (DOM + WASM bridge
19599-23939), then the remaining JS slices completing
4b, then 4c media codecs (19,350), 4d other pure engines
(8,669).

20 Dec 2026 (offline, browser tranche 4b slice 8 — JS
programme slice 8): js lines 19599–21685 added to
`components/js` (DOM native-methods helpers + WASM bridge
+ custom elements: DomScope, take/rekey wrappers,
dom_append/remove_child, Attr/NamedNodeMap,
compare/normalize/equality, validate_insert, XML/PI
helpers, namespace lookup, custom-element
upgrade/subtree, wasm_to_js/js_to_wasm, native_wasm_prim,
wasm_host_call, native_custom_elements; 19598 and 21686
blank — the slice stops before the 2,122-line
native_dom_method at 21687 rather than splitting it, so
slice 9 takes it whole plus percent_decode_str/
postMessage/window methods to 23939; slice map in
`components/js/README.md`). el.attributes
(NamedNodeMap/Attr, stable identity), customElements
(define/get/whenDefined, upgrade of existing elements)
and the WebAssembly bridge primitives are real now; the
prelude global count stays 301. But 27 native handlers
still return Undefined (native_dom_method among them)
and collection/dataset/classList synthesis is still
stubbed, so DOM methods proper, encodeURIComponent/atob
and new Error's message are stub-shaped, and fetch/XHR
reject at the network boundary. 39 components still
under `components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (js
341/341: 131 slice-1 + 45 slice-2 + 37 slice-3 + 31
slice-4 + 23 slice-5 + 27 slice-6 + 27 slice-7 + 20
new; no earlier pin needed re-pinning). Later-line stubs
are marked (D3): empty url/storage/history/LenaOS
objects, no typed-array globals, 27 native handlers
returning Undefined (event preventDefault, style
getPropertyValue and native_dom_method still
stub-shaped), deliver_mutations/make_selection/
queue_attribute_mutation inert/bare, values_same_object
false (so customElements.getName is null here),
origin_of/make_array_buffer/make_blob/make_typed/
make_stream empty/bare-shaped, plus builtin_object_get,
collection/dataset/classList/text-node/mutation helpers,
search_params_object/parse_url_parts/
percent_decode_str/b64_decode/typed_set, and slice 8's
bytes_of_value empty, shift_sibling_wrappers/
detach_text_wrapper inert, child_wrapper_at/
html_attr_name/is_comment_path/remove_attr_mutating
None/identity/false/None (so removeNamedItem does not
remove); host edges (principal_for_url, actor/write-
caller, hanglog, timer clock incl. ticks, en-GB locale,
WsMessage duplicated with inert poll_message,
resolve_url identity, reduced html Document/Element/
Node with no parser — slice 8 adds attr_namespaces and
a tag/[is=]-only query_all — layout always failing,
inert cookies, empty storage_partition, slice 6's
reduced CSS cascade, slice 7's JsRegex duplicated whole
from components/regex, Principal tier/request with
allowing permission checks, reduced net/http/fs shapes
so http_request always returns Err, and slice 8's wasm
module reduced to the shapes the bridge reads with
load() always failing — no WASM engine wired in, so
WebAssembly.validate is false and compile rejects
CompileError — plus slice 1's DOM/image/websocket/spin/
BrowserError) are documented boundaries, so the
component compiles standalone stripped. No `unsafe` in
the slice (48 documented non-verbatim lines: 25 D1, 9
D2, 16 D6, two lines both D2 and D6). Findings pinned
in component README/tests, fixes are Jeff's call: i64
crosses the WASM bridge as Number, losing precision
past 2^53; dom_append_child silently returns Undefined
for non-element parent/child and returns the child for
parent == child (not JS-reachable until slice 9).
Local-only: this and the previous twenty-five tranches
are unpushed (twenty-six in all; remote main still
55afc246; push approval expired, awaiting Jeff — not
retried). Next: JS slice 9 from source line 21687
(native_dom_method whole, 21687–23939), then the
remaining JS slices completing 4b, then 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 9 — JS
programme slice 9): js lines 21687–23936 added to
`components/js` (`native_dom_method` whole, 21687–23806,
one 2,120-line function not split, plus
percent_decode_str, native_post_message,
native_add/remove_event_listener and
native_window_method; planned end 23939 is not clean —
23938–23939 are `execute`'s doc comment, 23937 blank —
so the slice stops at 23936, the nearest clean boundary;
slice map in `components/js/README.md`). DOM methods
proper are real now (getElementById, querySelector,
createElement, removeChild, contains/closest/matches,
cloneNode, add/removeEventListener + dispatchEvent,
alert/confirm/prompt, postMessage microtask delivery);
the prelude global count stays 301. But 25 native
handlers still return Undefined (incl. native_noop,
whose real body is also Undefined) and insertion/
attribute-mutation/collection helpers are still
stubbed, so appendChild/setAttribute validate/return
but do not mutate the tree here, collections have no
length, encodeURIComponent/atob and new Error's message
are stub-shaped, and fetch/XHR reject at the network
boundary. 39 components still under `components/`. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (js 361/361: 131 slice-1 + 45 slice-2
+ 37 slice-3 + 31 slice-4 + 23 slice-5 + 27 slice-6 +
27 slice-7 + 20 slice-8 + 20 new; the slice-5 STUB DOM
pin honestly re-pinned as getElementById became real).
Later-line stubs are marked (D3): empty
url/storage/history/LenaOS objects, no typed-array
globals, 25 native handlers returning Undefined (event
preventDefault and style getPropertyValue still
stub-shaped), deliver_mutations/make_selection/
queue_attribute_mutation inert/bare, values_same_object
false (so customElements.getName is null here),
origin_of/make_array_buffer/make_blob/make_typed/
make_stream empty/bare-shaped, builtin_object_get,
collection/dataset/classList/text-node/mutation helpers,
search_params_object/parse_url_parts/b64_decode/
typed_set, slice 8's bytes_of_value empty,
shift_sibling_wrappers/detach_text_wrapper inert,
child_wrapper_at/html_attr_name/is_comment_path/
remove_attr_mutating None/identity/false/None, and
slice 9's native_noop Undefined, is_xml_name minimal
functional, validate_qualified_name accepting,
take_node None, dom_insert inert, node_index_of None,
element_matches_detached false, make_range/
make_tree_walker/canvas_context bare, exec_command
false; host edges (principal_for_url, actor/write-
caller, hanglog, timer clock incl. ticks, en-GB locale,
WsMessage duplicated with inert poll_message,
resolve_url identity, reduced html Document/Element/
Node with no parser — slice 9 adds find_by_id(_from)/
query_all_from/clone_element/closest_path/matches_path
walks with compound-selector-only matching and
Principal::authorize allowing — layout always failing,
inert cookies, empty storage_partition, slice 6's
reduced CSS cascade, slice 7's JsRegex duplicated whole
from components/regex, Principal tier/request with
allowing permission checks, reduced net/http/fs shapes
so http_request always returns Err, slice 8's wasm
module with load() always failing, plus slice 1's
DOM/image/websocket/spin/BrowserError) are documented
boundaries, so the component compiles standalone
stripped. No `unsafe` in the slice (39 documented
non-verbatim lines: 33 D1, 6 D6). Findings pinned in
component README/tests, fixes are Jeff's call: confirm
auto-accepts, prompt returns its default or "", alert
only logs; document.hasFocus() and queryCommandSupported
are hard-coded true, queryCommandValue "", getAnimations
always [], animate a finished stub, document.write
appends to body; JS appendChild validates and throws
for self/invalid/document appends, so dom_append_child's
silent-invalid behaviour is not what appendChild does.
Local-only: this and the previous twenty-six tranches
are unpushed (twenty-seven in all; remote main still
55afc246; push approval expired, awaiting Jeff — not
retried, no server used). Next: JS slice 10 from source
line 23938 (execute/init + Stage 70 web-API tail,
23938–~26200 suggested, split at a clean boundary),
then the remaining JS slices completing 4b, then 4c
media codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 10 — JS
programme slice 10): js lines 23938–26227 added to
`components/js` (execute/init, the Stage 70 web-API
first part — storage, URL/URLSearchParams, text codecs,
atob/btoa, encode/decodeURIComponent, matchMedia,
history, location snapshot, typed arrays, Date, the
LenaOS broker, clipboard/beacon/performance/crypto/CSS
handlers, event/computed-style methods, FormData/
WebSocket methods, dom_exception_code — and
`native_ctor` whole, 25605–26227; the suggested end
~26200 straddles it, so the slice extends to its close,
26228 blank; slice map in `components/js/README.md`).
Storage/URL/history/location, encodeURIComponent/atob,
Date statics, typed-array construction, the Error family
(`new Error('x').message` is `'x'`) and the other native
constructors are real now; the prelude global count
rises 301 → 312 (the 11 typed-array globals). But 12
native handlers still return Undefined (collection/
classlist/character-data/symbol-iterator/text-node/style
plus the new stream/mutation-observer/FileReader/
DOMParser/XMLSerializer/empty-array stubs) and
insertion/attribute-mutation/collection helpers and
`builtin_object_get` are still stubbed, so
appendChild/setAttribute validate/return but do not
mutate the tree here, collections have no length,
Date/typed-array/ArrayBuffer property access is
stub-shaped undefined, and fetch/XHR reject at the
network boundary. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests (js 385/385: 131
slice-1 + 45 slice-2 + 37 slice-3 + 31 slice-4 + 23
slice-5 + 27 slice-6 + 27 slice-7 + 20 slice-8 + 20
slice-9 + 24 new; stub-shaped pins honestly re-pinned as
storage/location/Error/encodeURIComponent/atob/Date/
typed/customElements.getName/preventDefault behaviour
became real). Later-line stubs are marked (D3): 12
native handlers returning Undefined, make_audio_context
bare, deliver_mutations/make_selection/
queue_attribute_mutation inert/bare, builtin_object_get,
collection/dataset/classList/text-node/mutation helpers,
shift_sibling_wrappers/detach_text_wrapper inert,
child_wrapper_at/html_attr_name/is_comment_path/
remove_attr_mutating None/identity/false/None,
is_xml_name minimal functional, validate_qualified_name
accepting, take_node None, dom_insert inert,
node_index_of None, element_matches_detached false,
make_range/make_tree_walker/canvas_context bare,
exec_command false; host edges (principal_for_url,
actor/write-caller, hanglog, timer clock incl. ticks and
no-RTC wall clock, en-GB locale, WsMessage duplicated
with inert poll_message and always-failing connect,
resolve_url identity, reduced html Document/Element/
Node with no parser and compound-selector-only matching,
Principal tier/can/request/effective_capabilities with
allowing checks, layout always failing, inert cookies,
empty storage_partition, reduced CSS cascade plus
reduced media/supports, JsRegex duplicated whole from
components/regex, reduced net/http/fs shapes so
http_request always returns Err, wasm module with load()
always failing, slice 10's boot-disk write
accepted-and-discarded so localStorage is in-memory
only, emergency reserve never releasing, system-broker
wrapper, real STORAGE_QUOTA/MAX_WEBSOCKETS values, perm
broker surface failing file/collection reads/writes,
process-global clipboard, plus slice 1's DOM/image/
websocket/spin/BrowserError) are documented boundaries,
so the component compiles standalone stripped. No
`unsafe` in the slice (105 documented non-verbatim
lines: 30 D1, 23 D2, 52 D6). Findings pinned in
component README/tests, fixes are Jeff's call:
encodeURIComponent and encodeURI are the same pct_encode
(encodeURI encodes `/`, both encode `!'()*`), decodeURI
decodes `%2F`, atob ignores invalid characters and btoa
encodes UTF-8 bytes, `storage.length` is a function,
URLSearchParams toString uses `%20` and `set()` moves
the key to the end, `new URL('not a url')` does not
throw, location with no base has protocol `:`, history
starts length 1 with an empty stack, 
`String.fromCodePoint(0x1F600).length` is 1, `Object(5)`
is `{}`, DOMException default name is `"DOMException"`,
Uint8Clamped rounds via round_js, crypto UUIDs ride the
fixed-seed random. Pushed: the previous twenty-seven
tranches went up in batches to remote main 567d088
(146 files verified pushed; no server used), and this
slice-10 tidy — differential re-pins and READMEs —
is pushed on top of that (the lib.rt header tidy
rides with slice 11, already in progress locally). Next: JS
slice 11 from source line 26229 (audio +
builtin_object_get + typed/dataview/blob/stream methods,
26229–~28500 suggested, split at a clean boundary),
then the remaining JS slices completing 4b, then 4c
media codecs (19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 11 — JS
programme slice 11): js lines 26229–28486 added to
`components/js` (audio helpers/context,
`builtin_object_get`, typed/dataview/blob/stream methods,
collection/dataset/classList/text-node/mutation helpers,
`is_xml_name`/`validate_qualified_name`, and
collection/classlist/character-data/text-node methods;
suggested end ~28500, nearest clean boundary at or before
it is `native_text_node_method`'s close at 28486, 28487
blank; slice map in `components/js/README.md`). Audio,
Date/typed-array/ArrayBuffer/Blob/Response property
access, typed/dataview/blob/stream methods, live
collections, dataset/classList, text nodes,
mutation-observer attribute records and
set/remove/toggleAttribute mutation are real now;
`tagName` is HTML-uppercase (`is_html_element` real — the
earlier lowercase pin was stub-shaped). But 4 native
handlers still return Undefined (style/FileReader/
DOMParser/XMLSerializer) and insertion helpers
(`take_node`/`dom_insert` and friends) and
selection/range/tree-walker/canvas helpers are still
stubbed, so appendChild/append/insertBefore
return/validate but do not insert here, and fetch/XHR
reject at the network boundary. 39 components still under
`components/`. All UNVERIFIED as Rattle; bodies verified
by stripped-Rust differential tests (js 409/409: 131
slice-1 + 45 slice-2 + 37 slice-3 + 31 slice-4 + 23
slice-5 + 27 slice-6 + 27 slice-7 + 20 slice-8 + 20
slice-9 + 24 slice-10 + 24 new; stub-shaped pins honestly
re-pinned as collections/attributes/text/typed/Date/
byteLength/audio/stream behaviour became real).
Later-line stubs are marked (D3): 4 native handlers
returning Undefined, shift_sibling_wrappers/
detach_text_wrapper inert, take_node None, dom_insert
inert, node_index_of None, element_matches_detached
false, make_selection/make_range/make_tree_walker/
canvas_context bare, exec_command false; host edges are
the documented boundaries, now including slice 11's
`browser::image` inflate/http_deflate reduced to
stored-block DEFLATE only (own stored output round-trips,
real compressed data rejected), so the component compiles
standalone stripped. No `unsafe` in the slice (74
documented non-verbatim lines: 11 D1, 3 D2, 60 D6; 2,184
of 2,258 lines byte-verbatim). Findings pinned in
component README/tests, fixes are Jeff's call:
`AudioContext.createBuffer` ignores its arguments
(length/duration always 0; decodeAudioData resolves an
empty buffer, currentTime never advances, state always
"running"), an invalid Date's `toISOString()` is
"Invalid Date" rather than a throw (timezone offset 0,
local getters are UTC), and `classList.value` is the raw
attribute with duplicates while `classList.length`
deduplicates. Local-only: this and the previous
twenty-eight tranches are unpushed (twenty-nine in all;
remote main still 55afc246; push approval expired,
awaiting Jeff — not retried, no server used). Next: JS
slice 12 from source line 28488
(shift_sibling_wrappers/take_node/dom_insert +
selection/range/tree-walker/canvas +
FileReader/DOMParser/XMLSerializer/style tail,
28488–30326 suggested whole, completing js.rs, split at
a clean boundary if needed), then 4c media codecs
(19,350), 4d other pure engines (8,669).

20 Dec 2026 (offline, browser tranche 4b slice 12 — JS
programme slice 12, FINAL): js lines 28488–30326 added to
`components/js` (insertion helpers
`shift_sibling_wrappers`/`take_node`/`dom_insert`/
`detach_text_wrapper`/`node_index_of`/
`element_matches_detached`, selection/range/tree-walker/
canvas, and the selection/range/walker/canvas/FileReader/
DOMParser/XMLSerializer/style native methods — the whole
remainder; slice map in `components/js/README.md`).
**js.rs is converted complete: all 30,326 lines, slices
1–12, zero D3 later-slice stubs remain in the JS
component**, so appendChild/append/insertBefore actually
insert and selection/range/tree-walker/canvas/style/
FileReader/DOMParser/XMLSerializer are real; fetch/XHR
still reject at the network boundary. 39 components
still under `components/`. All UNVERIFIED as Rattle;
bodies verified by stripped-Rust differential tests
(js 433/433: 131 slice-1 + 45 slice-2 + 37 slice-3 + 31
slice-4 + 23 slice-5 + 27 slice-6 + 27 slice-7 + 20
slice-8 + 20 slice-9 + 24 slice-10 + 24 slice-11 + 24
new; stub-shaped pins honestly re-pinned as insertion/
style/selection/range/canvas behaviour became real).
No later-line stubs remain; host edges are the documented
boundaries, now including slice 12's
`layout::measure_text_width` reduced to the fallback
advance (font_size × 0.6 per char) and `html::Document`'s
empty reduced scripts/stylesheets/fetched_images fields,
so the component compiles standalone stripped. No
`unsafe` in the slice (46 documented non-verbatim lines:
17 D1, 1 D2, 28 D6; 1,793 of 1,839 lines byte-verbatim).
Findings pinned in component README/tests, fixes are
Jeff's call: `Selection.containsNode` is always false
and `getRangeAt` with no range throws a plain string;
`Range.surroundContents` duplicates the text; TreeWalker
firstChild/nextSibling step the flat snapshot (filter
ignored); canvas `getLineDash` always `[]`,
`isPointInPath` always false, `createPattern` always
null; execCommand returns true for recognised-but-not-
applied commands; FileReader result/readyState are set
synchronously; XMLSerializer on a text node emits the
unescaped `#text` form. Local-only: this and the
previous twenty-nine tranches are unpushed (thirty in
all; remote main still 55afc246; push approval expired,
awaiting Jeff — not retried, no server used). Next in
the conversion inventory: 4c media codecs (19,350),
then 4d other pure engines (8,669) — tranche 4b
(JS+WASM) is complete with this slice.

20 Dec 2026 (offline, browser tranche 4c slice 1 — media
codecs, small foundational pieces first): four whole files
landed as four new components — `components/imdct-fft`
(`imdct_fft.rs`, 253 lines: mixed-radix 2/3/5 FFT + DCT-IV
wrapper), `components/opus-range` (`opus_range.rs`, 389:
RFC 6716 §4.1 range decoder, raw bits, tell/tell_frac),
`components/opus` (`opus.rs`, 513: TOC/packing codes 0–3,
OpusHead, inventory) and `components/opus-celt-alloc`
(`opus_celt_alloc.rs`, 320: CELT TF/spread/dynalloc/trim) —
1,475 source lines in all, every inventory figure
re-measured exact from `~/workspace/lenaos-beta101/slice6-docs`
(md5s in each component README). 43 components now under
`components/`. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (imdct-fft 21/21 against
direct DFT/DCT-IV definitions, opus-range 27/27, opus
29/29, opus-celt-alloc 15/15 — 92 checks in all, the alloc
suite building the sibling opus-range as `mod opus_range`
as hkdf builds sha256). No `unsafe` in any of the four
sources (grep; none added). Verbatim line checks: imdct-fft
206/211 body lines byte-verbatim (5 non-verbatim: 1 D1,
2 D6, 2 D4), opus-range 332/336 (1 D6, 3 D4), opus 436/440
(2 D4, 2 D6), opus-celt-alloc 246/250 (2 D2, 2 D4). The one
boundary is `NB_EBANDS = 21` duplicated from the later 4c
file `opus_celt_energy.rs`; `RangeDecoder` is the real
sibling component from this same slice, not a stub.
Findings pinned in component READMEs/tests, fixes are
Jeff's call: **an Opus code 3 packet with frame count
49..=63 panics** (48-entry frames array, duration check too
late) instead of erroring; **`icdf` does not validate ftb**
(ftb 32 shift masked in the -O build, no error flag) and
**`bits(32)` leaves the raw-bit window uncleared**, so the
next raw read repeats bytes; `bit_logp(0)` is always true
and free; FFT size contracts are `debug_assert`-only
(`FftPlan::new(0)` twiddle panics, `new(7)` computes via
the direct fallback, short buffers panic, odd-plan DCT-IV
truncates N); CELT alloc has no parameter validation
(band/LM/end/channels=0 panic, channels=3 silently reads
the next caps row, `start > end` still decodes
spread/trim, starved frames default with negative
bits_remaining and no error). Local-only: this and the
previous thirty tranches are unpushed (thirty-one in all;
remote main still 55afc246; push approval expired, awaiting
Jeff — not retried, no server used). Tranche 4c progress:
4 of 16 files done (1,475 of 19,350 lines, re-measured
total exact); remaining 12 files / 17,875 lines —
image.rs 3,592, vp8.rs 2,348, vorbis.rs 1,763,
opus_silk.rs 1,524, opus_celt_pvq.rs 1,453, video.rs 1,417,
opus_silk_synth.rs 1,377, opus_hybrid.rs 1,174,
opus_celt_energy.rs 933, opus_celt_synth.rs 924,
webm.rs 751, opus_celt_rate.rs 619. Next suggested slice:
4c slice 2, `opus_celt_energy.rs` (933, removes the
NB_EBANDS boundary, next CELT symbol stage) plus
`opus_celt_rate.rs` (619) if it fits whole — 1,552 lines —
then 4d other pure engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 2 — media
codecs, CELT energy/allocation stage pair): two whole files
landed as two new components — `components/opus-celt-energy`
(`opus_celt_energy.rs`, 933 lines: frame header gates, coarse
Laplace energies, prediction state, PLC decay, stage chain
through alloc/fine/shape/PCM entry points) and
`components/opus-celt-rate` (`opus_celt_rate.rs`, 619:
allocation computation with skip/intensity/dual-stereo,
prototype bisection/interpolation, fine/PVQ split, and
fine-energy decoding) — 1,552 source lines in all, inventory
figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in each
component README). Landing energy removes slice 1's
`NB_EBANDS = 21` boundary duplication in opus-celt-alloc
(import restored there; its README/test recipe updated and
re-run). 45 components now under `components/`. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (opus-celt-energy 17/17, opus-celt-rate
14/14 including a 1,728-combination invariant sweep, and
opus-celt-alloc re-run 15/15 — 46 checks in all, each suite
building the cyclic opus/opus-range/alloc/energy/rate
siblings as modules as hkdf builds sha256). No `unsafe` in
either source (grep; none added). Verbatim line checks:
opus-celt-energy 834/843 body lines byte-verbatim (9
non-verbatim: 4 D2, 3 D3, 2 D4, plus the marked D3 stub
block), opus-celt-rate 526/531 (3 D2, 2 D4). Boundaries:
opus/opus-range/opus-celt-alloc/opus-celt-rate are real
siblings (cyclic graph, as in the source); the one D3 stub
block is opus_celt_pvq (1,453) + opus_celt_synth (924),
later 4c files, so stage >= 3 returns zero shape
coefficients and stage >= 4 a zero-sample PCM frame while
stages 0–2 (coarse/alloc/fine) are real. Findings pinned in
component READMEs/tests, fixes are Jeff's call: **no
parameter validation on the direct entry points**
(decode_coarse_energy panics on LM >= 4 / channels == 3 /
end > 21, energy_abs on channel/band out of range;
compute_allocation does not panic on LM >= 4, channels == 3
or alloc_trim = 99, panics on start == end, channels == 0
and end > 21, and start > end panics in stereo but returns
coded_bands = end in mono); **energies are never clamped**
(all-0xff qi +28..+53, reconstructed energies to +90, carried
into later frames by the prediction state); starved budgets
and totals fall back silently with no error flag (all-0xff
frame is silence at the -28 floor); **decode_fine_energy
does not validate ebits** (31 wraps to f = 2**31 - 1 and a
-1.5 correction, 32 to f = -1, >= 33 errors but still
corrects); zero/negative caps still yield fine bits. Pushed
state, correcting the tail of the entries above: JS slices
11–12, the JS differential tests/READMEs and tranche 4c
slice 1 were pushed and verified at remote main 87bbe46
earlier today; this slice 2 (energy, rate, and the
opus-celt-alloc boundary removal) is local-only, saved on
disk awaiting Jeff's push approval — not retried unattended,
no server used. Tranche 4c progress: 6 of 16 files done
(3,027 of 19,350 lines); remaining 10 files / 16,323 lines —
image.rs 3,592, vp8.rs 2,348, vorbis.rs 1,763,
opus_silk.rs 1,524, opus_celt_pvq.rs 1,453, video.rs 1,417,
opus_silk_synth.rs 1,377, opus_hybrid.rs 1,174,
opus_celt_synth.rs 924, webm.rs 751. Next suggested slice:
4c slice 3, `opus_celt_pvq.rs` (1,453) plus
`opus_celt_synth.rs` (924) — 2,377 lines — which removes
energy's D3 stub block and completes the CELT decode chain,
then 4d other pure engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 3 — media
codecs, CELT shape/synthesis pair, CELT decode chain
complete): two whole files landed as two new components —
`components/opus-celt-pvq` (`opus_celt_pvq.rs`, 1,453 lines:
PVQ band-shape decoding, pulse cache, theta splits,
unranking, spreading rotation, stereo) and
`components/opus-celt-synth` (`opus_celt_synth.rs`, 924:
anti-collapse, energy finalisation, denormalisation, FFT
IMDCT/overlap-add, post-filter, de-emphasis, PCM decoder) —
2,377 source lines in all, inventory figures re-measured
exact from `~/workspace/lenaos-beta101/slice6-docs` (md5s in
each component README). Landing them removes
opus-celt-energy's D3 stub block (stage >= 3 shape and
stage >= 4 PCM are real; its README/test recipe updated and
re-run, as were the opus-celt-alloc/opus-celt-rate recipes
that build energy). 47 components now under `components/`.
All UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (opus-celt-pvq 17/17, opus-celt-synth
16/16 including FFT-vs-direct IMDCT, and re-runs
opus-celt-energy 17/17, opus-celt-alloc 15/15,
opus-celt-rate 14/14 — 79 checks in all, each suite
building the eight cyclic CELT siblings as modules as hkdf
builds sha256). No `unsafe` in either source (grep; none
added). Verbatim line checks: opus-celt-pvq 1,346/1,352
body lines byte-verbatim (6 non-verbatim: 4 D2, 2 D4),
opus-celt-synth 873/889 (7 D1 alloc:: -> std::, 7 D2,
2 D4). Boundaries: all eight CELT siblings are real
components (cyclic graph, as in the source); no D3 stubs
remain in the CELT chain. Findings pinned in component
READMEs/tests, fixes are Jeff's call: **decode_shape
validates almost nothing** (lm >= 4 / end > 21 panic, but
channels == 0, channels == 3, spread == 9 and
coded_bands > end decode as given); zero-pulse bands are
noise-filled, not silent (zero-bit mono LM3 shape: all 800
bins non-zero, norm ~sqrt(21) — silence is the -28 energy
floor at denormalisation); helper domains unchecked
(get_pulses(-5) = -5, pvq_codebook_size saturates at
u32::MAX, log2_frac(0) = -8, bitexact_cos(32767) = -36540
outside Q15, decode_pulses n/k == 0 no panic, short iy
panics); **synth direct entry points likewise**
(finalise_energy/anti_collapse panic on channels == 3 /
end > 21 / lm >= 4, negative bits_left finalises nothing,
imdct_block n == 0/7 compute, short out panics,
window_rise has no bounds check, sqrt_f32(negative) = 0,
exp2_f32 clamps to +-60; SILK/hybrid packets error by
name). Pushed state: remote main still 87bbe46 (JS
complete + 4c slice 1, verified earlier today); slice 2
(energy, rate, alloc boundary removal) and this slice 3
(pvq, synth, energy stub removal, alloc/rate recipe
updates) are local-only, saved on disk awaiting Jeff's
push approval — not retried unattended, no server used.
Tranche 4c progress: 8 of 16 files done (5,404 of 19,350
lines); remaining 8 files / 13,946 lines — image.rs
3,592, vp8.rs 2,348, vorbis.rs 1,763, opus_silk.rs 1,524,
video.rs 1,417, opus_silk_synth.rs 1,377, opus_hybrid.rs
1,174, webm.rs 751. Next suggested slice: 4c slice 4,
`opus_silk.rs` (1,524) plus `opus_silk_synth.rs` (1,377)
— 2,901 lines — completing the SILK chain next to the
finished CELT chain, then opus_hybrid (1,174) joining
them, then 4d other pure engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 4 — media
codecs, SILK bitstream/synthesis pair, SILK chain complete
next to the finished CELT chain): two whole files landed as
two new components — `components/opus-silk`
(`opus_silk.rs`, 1,524 lines: header VAD/LBRR flags, LBRR
and regular frames interleaved mid/side, stereo weights,
mid-only, frame type, gains, NLSF stage 1/2, LSF
interpolation, voiced LTP, LCG seed, excitation
rate/pulse-count/shell/LSB/sign decoding, every PDF table)
and `components/opus-silk-synth` (`opus_silk_synth.rs`,
1,377: NLSF reconstruction/stabilisation, LSF
interpolation, NLSF-to-LPC with range/prediction-gain
limiting, excitation dequantization, LTP/LPC synthesis,
stereo unmixing, resampling to 48 kHz, FEC recovery,
concealed-audio advance, resampler priming) — 2,901 source
lines in all, inventory figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in each
component README). 49 components now under `components/`.
All UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (opus-silk 21/21 including an invariant
sweep, opus-silk-synth 20/20, and sanity re-runs of the
unaffected opus 29/29 and opus-range 27/27 siblings — 97
checks in all, each suite building its siblings as modules
as hkdf builds sha256; generated tests/lib.rs deleted,
none remain). No `unsafe` in either source (grep; none
added). Verbatim line checks: opus-silk 1,451/1,455 body
lines byte-verbatim (4 non-verbatim: 2 D2, 2 D4),
opus-silk-synth 1,292/1,299 (1 D1 alloc:: -> std::, 4 D2,
2 D4). Boundaries: opus/opus-range are real siblings from
slice 1 and opus-silk is this same slice; no D3 stub is
carried — the later opus_hybrid file (slice 5) joins SILK
to CELT through decode_silk_layer/
decode_frame_with_decoder on the shared range decoder, and
until then hybrid packets decode their SILK layer and stop
at the CELT section (opus-silk) or error by name in the
single-mode PCM decoder (opus-silk-synth), exactly as the
source does. Findings pinned in component READMEs/tests,
fixes are Jeff's call: **starved/corrupt SILK frames decode
on with no error flag** (1-byte 0xff WB frame tell 688
bits, 100-byte 0xff tell 2981 bits against an 800-bit
frame, range_error false; all-0xff LBRR saturates at
log-gains 63, stage-2 +10, extra LSBs 10, pulse magnitudes
in the thousands); **gain_q16 does not clamp its domain**
(-1 -> 69632, 64 -> 1979711488, log2lin saturates at
3967/0, i32 extremes wrap: MAX -> 0, MIN -> MAX); **pub
packet/frame fields are trusted** (frame_count > 12 and a
crafted LBRR subframes == 0 panic in opus-silk; crafted
frame_samples/subframes/stage1/pitch lags panic in
synth_packet, zero voiced gains give non-finite PCM,
intervals == 0 is Ok(0) and extra intervals append before
erroring); **synth direct entry points likewise**
(reconstruct_nlsf_q15 stage1 >= 32 and lpc_from_nlsf_q15
order 11/15/17 panic, order 0/1/2/9/10 compute, extreme
residuals still stabilise); **PCM output overshoots
[-1, 1]** (all-0xff WB mono peak 1.08, resampler overshoot;
all-zero packet near-silence at max 0.00043, not silence;
a DTX second frame errors after the first frame's 960
samples are appended). Pushed state: remote main still
87bbe46 (JS complete + 4c slice 1, verified earlier
today); slices 2 (energy, rate, alloc boundary removal),
3 (pvq, synth, energy stub removal, alloc/rate recipe
updates) and this slice 4 (opus-silk, opus-silk-synth)
are local-only, saved on disk awaiting Jeff's push
approval — not retried unattended, no server used.
Cumulative exact ready-to-push scope, 22 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/{README.md,
src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}. Tranche 4c progress: 10 of 16
files done (8,305 of 19,350 lines); remaining 6 files /
11,045 lines — image.rs 3,592, vp8.rs 2,348, vorbis.rs
1,763, video.rs 1,417, opus_hybrid.rs 1,174, webm.rs 751.
Next suggested slice: 4c slice 5, `opus_hybrid.rs` (1,174)
joining the finished SILK and CELT chains, then the
remaining 4c files, then 4d other pure engines (8,669)
after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 5 — media
codecs, hybrid join plus WebM demuxer, Opus chain complete):
two whole files landed as two new components —
`components/opus-hybrid` (`opus_hybrid.rs`, 1,174 lines: the
unified Opus PCM decoder joining the finished SILK and CELT
chains — hybrid crossover on the shared range decoder,
redundancy cross-fade, LBRR FEC recovery, PLC/DTX
concealment, mode-transition resets) and `components/webm`
(`webm.rs`, 751: EBML/Matroska demuxer, lacing, VP8-only
with VP9/AV1/H.264 rejected by name, audio frame refs) —
1,925 source lines in all, inventory figures re-measured
exact from `~/workspace/lenaos-beta101/slice6-docs` (md5s in
each component README). Hybrid packets no longer stop at the
CELT section: every mode decodes to PCM through
OpusPcmDecoder, no D3 stub remains in the Opus chain, and
the opus-silk/opus-silk-synth/opus-celt-synth boundary notes
were updated (their suites re-run). 51 components now under
`components/`. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (opus-hybrid 20/20 including
a 32-configuration sweep, webm 14/14 on hand-built EBML
fixtures, and re-runs opus-silk 21/21, opus-silk-synth 20/20,
opus-celt-synth 16/16 — 91 checks in all, each suite building
its siblings as modules as hkdf builds sha256; generated
tests/lib.rs deleted, none remain). No `unsafe` in either
source (grep; none added). Verbatim line checks: opus-hybrid
1,002/1,018 body lines byte-verbatim (16 non-verbatim: 1 D1,
13 D2, 2 D4), webm 716/719 (2 D1, 1 D4). Boundaries: all ten
Opus siblings are real components; webm has no cross-file
dependencies. Findings pinned in component READMEs/tests,
fixes are Jeff's call: **starved hybrid frames decode on
with no error flag** (1-byte frame yields the full 960
samples; all-0xff full-band hybrid peaks at 1.08, outside
[-1, 1], no clipping); **decode_plc silently clamps
channels to 1..=2** (0 mono, 3 stereo) instead of erroring;
PLC without history is counted silence, DTX is
comfort/silence not a transition, FEC errors by name
appending nothing; **webm truncation errors by the first
missing piece** (cut inside Segment reports "no Segment"),
keyframe_at_or_before assumes timestamp order, and
frame_bytes trusts the pub FrameRef fields (crafted
out-of-range ref yields empty, not an error). Pushed state:
remote main still 87bbe46 (JS complete + 4c slice 1,
verified earlier today); slices 2 (energy, rate, alloc
boundary removal), 3 (pvq, synth, energy stub removal,
alloc/rate recipe updates), 4 (opus-silk, opus-silk-synth)
and this slice 5 (opus-hybrid, webm, silk/silk-synth/
celt-synth boundary-note updates) are local-only, saved on
disk awaiting Jeff's push approval — not retried unattended,
no server used. Cumulative exact ready-to-push scope, 28
files: README.md; components/opus-celt-energy/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-celt-synth/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk-synth/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,tests/differential.rs}.
Tranche 4c progress: 12 of 16 files done (10,230 of 19,350
lines); remaining 4 files / 9,120 lines — image.rs 3,592,
vp8.rs 2,348, vorbis.rs 1,763, video.rs 1,417. Next
suggested slice: 4c slice 6, `vorbis.rs` (1,763) alone (the
other audio codec, next to the finished Opus chain), then
video.rs (1,417) joining webm/vp8, then 4d other pure
engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 6 — media
codecs, Vorbis alone, the other audio codec next to the
finished Opus chain): one whole file landed as one new
component — `components/vorbis` (`vorbis.rs`, 1,763 lines:
identification/comment/setup headers in Ogg three-packet and
WebM A_VORBIS CodecPrivate forms, codebooks, floor 1
synthesis with floor 0 parsed and named unsupported at
decode, residues 0/1/2, mappings/coupling, modes, FFT/direct
IMDCT, window/overlap-add to interleaved f32 PCM) — inventory
figure re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the component
README). 52 components now under `components/`. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (vorbis 28/28 on hand-built headers, direct
and FFT IMDCT tails against the spec formula in f64, and an
imdct-fft re-run 21/21 — 49 checks in all, the vorbis suite
building the imdct-fft sibling as a module as hkdf builds
sha256; generated tests/lib.rs deleted, none remain).
Preflight (`tools/preflight/preflight.py vorbis`) clean:
1 clause, 0 errors/warnings — contract-layer lint only, not
proof. No `unsafe` in the source (grep; none added). Verbatim
line check: vorbis 1,714/1,724 body lines byte-verbatim (10
non-verbatim: 8 D1, 1 D2, 1 D4). Boundaries: imdct-fft is the
real sibling from slice 1; no D3 stub is carried. Findings
pinned in component README/tests, fixes are Jeff's call:
**a setup header of 1–6 bytes starting with 0x05 panics**
(the signature check slices data[1..7]) instead of erroring,
while empty/wrong-byte headers error cleanly; **PCM is never
clipped to [-1, 1]** (max floor over unit residue peaks 15.29,
large codebook minimum ~1957); trailing bytes ignored in
headers and packets, split_codec_private accepts empty parts,
vendor lossy UTF-8 with comment bodies counted not kept; a
sparse-unused codebook parses (silent packets decode, nonzero
floors fail at the classbook); residue ranges clamp to the
half-block and an oversized partition silently skips residue;
floor-1 y above the multiplier range accepted; failed packets
advance neither counters nor overlap state, reset() keeps
counters. Pushed state: remote main still 87bbe46 (JS
complete + 4c slice 1, verified earlier today); slices 2
(energy, rate, alloc boundary removal), 3 (pvq, synth, energy
stub removal, alloc/rate recipe updates), 4 (opus-silk,
opus-silk-synth), 5 (opus-hybrid, webm, silk/silk-synth/
celt-synth boundary-note updates) and this slice 6 (vorbis)
are local-only, saved on disk awaiting Jeff's push approval —
not retried unattended, no server used. Cumulative exact
ready-to-push scope, 31 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-celt-alloc/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-pvq/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-synth/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/{README.md,
src/lib.rt,tests/differential.rs}; components/webm/{README.md,
src/lib.rt,tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs}. Tranche 4c
progress: 13 of 16 files done (11,993 of 19,350 lines);
remaining 3 files / 7,357 lines — image.rs 3,592, vp8.rs
2,348, video.rs 1,417. Next suggested slice: 4c slice 7,
`image.rs` (3,592) alone with a small D3 stub for vp8's
decode_alpha/decode_vp8 (image and vp8 are cyclic; vp8 needs
image's Image/check_dims/decode_vp8l_sized, a wider surface),
then vp8.rs removing the stub, then video.rs (1,417) joining
webm/vp8/opus/vorbis/image, then 4d other pure engines
(8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 7 — media
codecs, image alone with the small D3 vp8 stub): one whole
file landed as one new component — `components/image`
(`image.rs`, 3,592 lines: DEFLATE inflate plus zlib/gzip/
HTTP-deflate bodies, PNG types 0/2/3/4/6 at bit depths
1/2/4/8/16 with all filters/Adam7/PLTE+tRNS,
baseline/extended/progressive JPEG, GIF with animation
compositing, WebP container with VP8L lossless stills and
animated frames, bounded SVG rasteriser with intrinsic
size/ratio rules; pixels 0xAARRGGBB, caps 4096 per dimension
and 1,048,576 pixels) — inventory figure re-measured exact
from `~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). Image and vp8 are cyclic, so the three
`crate::vp8` call sites (decode_alpha once, decode_vp8 twice)
resolve to a small marked D3 stub module at the end of
`src/lib.rt` erroring by name; slice 8 lands vp8 (which needs
image's wider Image/check_dims/decode_vp8l_sized surface,
widened pub as D6 here) and deletes the stub. Until then lossy
WebP errors through the stub; VP8L is real and complete. 53
components now under `components/`. All UNVERIFIED as Rattle;
bodies verified by stripped-Rust differential tests (image
51/51 on hand-built PNGs, embedded Pillow PNG/JPEG/GIF/WebP
fixtures, Python zlib/gzip bodies, SVG cases and a
truncation/byte-flip sweep, and a webm sanity re-run 14/14 —
65 checks in all; generated tests/lib.rs deleted, none
remain). Preflight (`tools/preflight/preflight.py image`)
clean: 1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep; none
added). Verbatim line check: image 3,555/3,565 body lines
byte-verbatim (10 non-verbatim: 4 D1, 3 D2, 1 D4, 2 D6), plus
the appended D3 stub module. Findings pinned in component
README/tests, fixes are Jeff's call: **checksums are uneven**
(PNG CRCs and zlib Adler-32 unverified, gzip CRC verified,
multi-member gzip concatenates, trailing junk after gzip
errors; trailing garbage after PNG IEND ignored and
PNG/JPEG/GIF missing a final trailer byte still decode, a
truncated WebP chunk errors by size); **format_name does not
know SVG** ("unknown", describe inherits it) though decode
accepts it; **GIF canvas comes from the frames, not the
logical screen** (header width 0 decodes at frame size, 0-1cs
delays clamp to 100 ms); SVG text/paths not rendered,
missing/percentage dims give the concrete 300x150 default as
intrinsic size, zero width kept as intrinsic 0 with no ratio,
negative width absent, em/in units convert, oversized dims
error; 16-bit PNG samples scale by the high byte; caps fail
closed (1024x1024 exactly at the pixel cap decodes); and a
measured robustness sweep (every truncation and single-byte
0x00/0x80/0xff flip of the fixtures through the public entry
points) found no panics. Pushed state: remote main still
87bbe46 (JS complete + 4c slice 1, verified earlier today);
slices 2 (energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe updates), 4
(opus-silk, opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates), 6 (vorbis)
and this slice 7 (image) are local-only, saved on disk
awaiting Jeff's push approval — not retried unattended, no
server used. Cumulative exact ready-to-push scope, 34 files:
README.md; components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-celt-alloc/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-pvq/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-synth/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/{README.md,
src/lib.rt,tests/differential.rs}; components/webm/{README.md,
src/lib.rt,tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this scope.)
Tranche 4c progress: 14 of 16 files done (15,585 of 19,350
lines); remaining 2 files / 3,765 lines — vp8.rs 2,348,
video.rs 1,417. Next suggested slice: 4c slice 8, `vp8.rs`
(2,348) alone, removing image's D3 stub and making lossy WebP
real, then video.rs (1,417) joining webm/vp8/opus/vorbis/
image, then 4d other pure engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 8 — media
codecs, vp8 alone, lossy WebP real): one whole file landed as
one new component — `components/vp8` (`vp8.rs`, 2,348 lines:
VP8 key frames (lossy WebP) and inter frames (WebM video) —
boolean entropy decoder, segmentation/loop-filter/quantiser
header, intra prediction (16x16 and 4x4 B_PRED), inter
prediction against last/golden/altref references with
nearest/near/zero/new/split motion vectors and sixtap or
bilinear sub-pixel interpolation, DCT tokens in 1/2/4/8
partitions, dequantisation, inverse WHT + DCT, normal/simple
loop filter, YUV 4:2:0 to RGB with libwebp fancy chroma
upsampling, stateful Vp8Decoder, and decode_alpha for the
WebP ALPH chunk) — inventory figure re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the component
README). Landing it deletes image's D3 stub: lossy WebP
(VP8 stills, ALPH + VP8, animated lossy frames) decodes
through the real sibling, image's header/README/test recipe
updated and its lossy check re-pinned from stub-error to real
decoding. 54 components now under `components/`. All
UNVERIFIED as Rattle; bodies verified by stripped-Rust
differential tests (vp8 26/26 on embedded Pillow/libwebp
lossy fixtures and an ffmpeg/libvpx key+inter stream, and an
image re-run 51/51 — 77 checks in all, each suite building
the cyclic image/vp8 siblings as modules as hkdf builds
sha256; generated tests/lib.rs deleted, none remain).
Measured correctness: libwebp fixtures byte-exact at sampled
pixels; the libvpx stream byte-exact against libvpx YUV
planes through the libwebp conversion (all 6 frames, every
pixel). Preflight (`tools/preflight/preflight.py vp8 image`)
clean: 2 clauses, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep; none
added). Verbatim line check: vp8 2,315/2,319 body lines
byte-verbatim (4 non-verbatim: 2 D1, 1 D2, 1 D4). Boundaries:
image is the real sibling from slice 7; no D3 stub remains in
either component. Findings pinned in component README/tests,
fixes are Jeff's call: **starved/corrupt frames decode on
with no error flag** (boolean decoder reads zeroes past the
buffer — key frame truncated to its 10-byte header, 3-byte
inter frame, huge first-partition size and trailing junk all
decode Ok with garbage pixels), **version and scale bits
unvalidated** (versions 0-7 identical, scale bits masked),
**resized key frame then old-size inter frame decodes at the
new dimensions**, **decode_alpha width 0 / height > 1 /
horizontal filter panics** (raw trailing bytes and header
high bits ignored, 0x0 Ok). Pushed state: remote main still
87bbe46 (JS complete + 4c slice 1, verified earlier today);
slices 2 (energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe updates), 4
(opus-silk, opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates), 6
(vorbis), 7 (image) and this slice 8 (vp8, image stub
removal/header/README/recipe updates) are local-only, saved
on disk awaiting Jeff's push approval — not retried
unattended, no server used. Cumulative exact ready-to-push
scope, 37 files: README.md; components/opus-celt-energy/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-rate/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-alloc/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-pvq/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-synth/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk-synth/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-hybrid/{README.md,src/lib.rt,
tests/differential.rs}; components/webm/{README.md,
src/lib.rt,tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}. (tools/preflight/ is
separate local work, not in this scope.) Tranche 4c
progress: 15 of 16 files done (17,933 of 19,350 lines);
remaining 1 file / 1,417 lines — video.rs. Next suggested
slice: 4c slice 9, `video.rs` (1,417) alone, joining
webm/vp8/opus/vorbis/image and completing 4c, then 4d other
pure engines (8,669) after 4c.

20 Dec 2026 (offline, browser tranche 4c slice 9 — media
codecs, video alone, tranche 4c complete): one whole file
landed as one new component — `components/video`
(`video.rs`, 1,417 lines: the <video> player state machine
joining webm demux, vp8 key/inter/invisible decoding with
exact seek by re-decode from the key frame at or before the
target, opus head/inventory and one-shot PCM across
CELT/SILK/hybrid with DTX counted, vorbis one-shot PCM at
native rate, and the streaming A/V-sync path — 48 kHz stereo
i16 timeline queue, 240 ms target / 400 ms hold / 120 ms
drop-late, OpusHead pre-skip and gain, seek warmup, LBRR FEC
recovery, PLC/DTX concealment, Vorbis resampled to 48 kHz,
counted silence, audio_generation flush signalling — plus
play/pause/toggle/seek/poll/loop and native-controls hit
geometry) — inventory figure re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). No sibling header/README/test recipe named
video as a later file, so no sibling files changed. 55
components now under `components/`. All UNVERIFIED as Rattle;
bodies verified by stripped-Rust differential tests (video
53/53 on hand-built WebM fixtures carrying the libvpx
key+inter frames, synthetic Opus packets and a minimal
Vorbis CodecPrivate, and re-runs webm 14/14, vp8 26/26,
vorbis 28/28, opus-hybrid 20/20 — 141 checks in all, the
video suite building all fifteen siblings as modules as hkdf
builds sha256; generated tests/lib.rs deleted, none remain).
Preflight (`tools/preflight/preflight.py video`) clean:
1 clause, 0 errors/warnings — contract-layer lint only, not
proof. No `unsafe` in the source (grep; none added).
Verbatim line check: video 1,351/1,362 body lines
byte-verbatim (11 non-verbatim: 8 D1, 2 D2, 1 D4).
Boundaries: image, opus, opus-celt-synth, opus-hybrid,
vorbis, vp8 and webm are all real siblings; no D3 stub is
carried. Findings pinned in component README/tests, fixes
are Jeff's call: **width/height report the track header, not
the decoded image** (320x240 header over 64x48 frames, 0x0
with no header); **a future first frame displays at position
0 and an inter-first file constructs Ok** with error set and
no image; **invisible frames decode only when the next shown
frame is due** and out-of-order timestamps display by file
order; **zero-duration playback never ends or loops**, loop
wraps by one modulo, is_paused() is true when Ended, tick
regression is credited; **one-shot Opus ignores pre-skip/
gain and reports the last packet's channels** (stereo-then-
mono labelled mono), empty A_OPUS refs return Some(Ok) with
0 channels while has_opus_audio() is false; **streaming gaps
pad by allocating the whole gap** (packet at 10 s: first
240 ms take_audio counts 476,160 silence frames, no
timestamp cap); **corrupt Opus framing resumes on the next
take_audio with audio_error retained**, underrun counter
never observed to move; **Vorbis streaming consumes the
packet at the position as warmup and never flushes the
tail** (one-shot 1,280 samples, streaming 1,248 at 48 kHz),
bad Vorbis CodecPrivate still has_vorbis_audio() true with
empty streaming; muted/NaN volume submit counted silence,
over-buffered sink holds but stale audio still drops first,
controls_hit NaN box returns PlayPause. Pushed state: remote
main still 87bbe46 (JS complete + 4c slice 1, verified
earlier today); slices 2 (energy, rate, alloc boundary
removal), 3 (pvq, synth, energy stub removal, alloc/rate
recipe updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth boundary-note
updates), 6 (vorbis), 7 (image), 8 (vp8, image stub
removal/header/README/recipe updates) and this slice 9
(video) are local-only, saved on disk awaiting Jeff's push
approval — not retried unattended, no server used.
Cumulative exact ready-to-push scope, 40 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-celt-alloc/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-pvq/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-synth/{README.md,
src/lib.rt,tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/{README.md,
src/lib.rt,tests/differential.rs}; components/webm/{README.md,
src/lib.rt,tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,tests/differential.rs};
components/vp8/{README.md,src/lib.rt,tests/differential.rs};
components/video/{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this scope;
fixing its 27 reported errors remains queued within the
Rattle stream before GUID linking.) Tranche 4c progress:
16 of 16 files done (19,350 of 19,350 lines) — tranche 4c
complete. Next suggested slice: tranche 4d other pure
engines (8,669 lines in the inventory, of which i18n's 279
are already done, leaving 8 files / 8,390 lines — mp3 1,705,
pcm 520, tts 844, hid_report 585, bidi 647, ttf 1,277,
pdf 2,348, sbc 464), starting with the smallest pure codecs
(sbc.rs 464 or pcm.rs 520) or pdf.rs (2,348) alone by
appetite; not started here.

20 Dec 2026 (offline, tranche 4d slice 1 — other pure
engines, the small pure codecs/parsers): three whole
files landed as three new components — `components/sbc`
(`sbc.rs`, 464 lines: A2DP SBC encoder, mandatory subset
16/32/44.1/48 kHz mono/stereo 16 blocks 8 subbands
loudness/SNR, fitted 80-tap pseudo-QMF analysis, scale
factors, spec bit allocation, CRC-8, quantised packing,
pending leftover PCM, parse_header, selftest),
`components/pcm` (`pcm.rs`, 520: RMS/peak, FNV-1a
checksum, linear resample to stereo 48 kHz, 31-tap FIR
decimation to 16 kHz mono, USB-capture deinterleave/
resample, VAD state machine, vad_trim, WAV encoder,
vad_selftest) and `components/hid-report`
(`hid_report.rs`, 585: USB boot keyboard/mouse report
parser, ASCII tables, UK/US layout, AltGr/dead-key/
Ctrl+Shift+U IME, press/release diffing, mouse tracking
with configurable clamp bounds) — 1,569 source lines in
all, inventory figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in each
component README). 58 components now under `components/`.
All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (sbc 18/18, pcm 19/19
building the ai-math sibling as a module as hkdf builds
sha256, hid-report 18/18 — 55 checks in all, including
both in-source selftests whole; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py sbc pcm hid-report`)
clean: 3 clauses, 0 errors/warnings — contract-layer
lint only, not proof. No `unsafe` in any source (grep;
none added). Verbatim line checks: sbc 435/442 body
lines byte-verbatim (7 non-verbatim: 5 D1, 1 D2, 1 D4),
pcm 489/507 (9 D1, 8 D2, 1 D4), hid-report 558/559
(1 D4). Boundaries: pcm's ai-math is the real sibling;
super::SAMPLE_RATE is the literal 48_000; sbc/pcm
println! is std (host logging edge); no D3 stub is
carried. (piper's D5 duplicated pcm helpers now have
this canonical home; de-duplicating them is a
compile-later linking question, not done here.)
Findings pinned in component READMEs/tests, fixes are
Jeff's call: **sbc config is trusted, not validated,
and blocks/subbands are only half-used** (unknown rate
encodes as 48 kHz; blocks=4/subbands=4 panics, blocks=32
consumes 512 interleaved samples but encodes the first
256 into 110 bytes where frame_length() says 208,
blocks=0 panics; bitpool 0/54/255 encode, mono 255
allocates 36 bits to one subband past the u32
quantiser; parse_header verifies no CRC and maps
joint/dual to 2 channels); **the VAD enforces neither
frame size nor threshold** (two 1-sample loud frames
trigger, NaN never triggers, negative triggers on
silence), the FIR decimator overshoots at the edges
(4000 in, 4495 out), deinterleave truncates/clamps and
panics on an absurd channel count, WAV rate is
unvalidated (0 writes, near-u32::MAX wraps byte-rate);
**HID extended/navigation keys land in unicode with
ascii 0**, not the documented ascii delivery, and the
UK #/~ remap is unreachable behind its ascii-0 table
entry, phantom state overwrites pressed_keys before
detection (six keycode-1 releases, held keys never
released), duplicate keycodes press twice (Caps Lock
toggles twice), release ascii uses current shift/caps,
absorbed IME keys still release, keypad/F-keys are
ascii 0 with Num Lock inert. Pushed state: remote main
still 87bbe46 (JS complete + 4c slice 1, verified
earlier today); 4c slices 2 (energy, rate, alloc
boundary removal), 3 (pvq, synth, energy stub removal,
alloc/rate recipe updates), 4 (opus-silk,
opus-silk-synth), 5 (opus-hybrid, webm, silk/
silk-synth/celt-synth boundary-note updates), 6
(vorbis), 7 (image), 8 (vp8, image stub removal/
header/README/recipe updates), 9 (video) and this 4d
slice 1 (sbc, pcm, hid-report) are local-only, saved on
disk awaiting Jeff's push approval — not retried
unattended, no server used. Cumulative exact
ready-to-push scope, 49 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/{README.md,
src/lib.rt,tests/differential.rs}; components/image/
{README.md,src/lib.rt,tests/differential.rs};
components/vp8/{README.md,src/lib.rt,
tests/differential.rs}; components/video/{README.md,
src/lib.rt,tests/differential.rs}; components/sbc/
{README.md,src/lib.rt,tests/differential.rs};
components/pcm/{README.md,src/lib.rt,
tests/differential.rs}; components/hid-report/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.) Tranche
4d progress: 4 of 9 files done (1,848 of 8,669 lines,
counting i18n's 279 already done); remaining 5 files /
6,821 lines — mp3 1,705, tts 844, bidi 647, ttf 1,277,
pdf 2,348. Next suggested slice: 4d slice 2, bidi.rs
(647) + tts.rs (844) as the next small pure pair, then
mp3.rs (1,705), ttf.rs (1,277) and pdf.rs (2,348)
alone; not started here.

20 Dec 2026 (offline, tranche 4d slice 2 — other pure
engines, bidi + tts): two whole files landed as two new
components — `components/bidi` (`bidi.rs`, 647 lines:
bounded UAX #9 for one line — W1–W7/N1/N2 resolution,
I1/I2 implicit levels, L2 reordering, bracket mirroring,
explicit embeddings/overrides/isolates, Arabic shaping
to Presentation Forms-B with lam-alef ligatures, atom-
level ordering for inline layout) and `components/tts`
(`tts.rs`, 844: phonemise — English letter-to-sound
rules, 213-entry exception dictionary, number/ordinal/
currency/percent expansion, punctuation pauses, crude
stress — and synthesise, a Klatt-style cascade formant
synth at 22050 Hz mono) — 1,491 source lines in all,
inventory figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in each
component README). 60 components now under `components/`.
All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (bidi 13/13, tts 10/10
building the ai-math sibling as a module as hkdf builds
sha256 — 23 checks in all; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py bidi tts`) clean:
2 clauses, 0 errors/warnings — contract-layer lint only,
not proof. No `unsafe` in either source (grep; none
added). Verbatim line checks: bidi 617/622 body lines
byte-verbatim (5 non-verbatim: 3 D1, 1 D2, 1 D4) plus
the appended D5 table, tts 824/829 (3 D1, 1 D2, 1 D4).
Boundaries: bidi's generated `arabic_forms.rs` table
(41 lines) is duplicated verbatim as D5 so shaping is
real, not stubbed — layout's identity `shape_arabic`
stub can now use this sibling, and piper's D5 copy of
the tts phonemise chain can now be reconciled with the
canonical tts component; neither reconciliation is done
in this slice. tts's ai-math is the real sibling; no D3
stub is carried. Findings pinned in component
READMEs/tests, fixes are Jeff's call: **phonemise
panics on non-ASCII letters** (tokeniser keeps any
alphanumeric, word scanner slices by byte index —
"café", Arabic text and a lone "£" all panic; emoji are
safe separators), unparseable numbers vanish silently
(23-digit overflow, "1.2.3", digits in "123abc"), commas
anywhere ignored ("1,00" is a hundred), ".5"/"5." read
as "five", a trillion reads "thousand billion", ordinal
suffixes unchecked ("2th" is "second"), money reads
fraction then unit with no pence, pauses stack (comma
plus word gap 4 SIL against the doc's 3, ellipsis 15),
stress on every word but short exceptions, synthesise
peak-normalises any non-empty utterance to exactly
24000 and is deterministic; **bidi isolates are treated
as embeddings with FSI by paragraph direction** (source-
documented), letters outside the 36-row forms table
stay unshaped, lam-alef split by a vowel mark does not
ligature, ZWNJ/ZWJ are kept in visual output, has_rtl
counts a lone RLM, atom_class is first-strong-wins
("1a" is L) and unknown atom bytes are neutral.
Pushed state: remote main still 87bbe46 (JS complete +
4c slice 1, verified earlier today); 4c slices 2
(energy, rate, alloc boundary removal), 3 (pvq, synth,
energy stub removal, alloc/rate recipe updates), 4
(opus-silk, opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates), 6
(vorbis), 7 (image), 8 (vp8, image stub removal/header/
README/recipe updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report) and this 4d slice 2 (bidi, tts) are
local-only, saved on disk awaiting Jeff's push approval
— not retried unattended, no server used. Cumulative
exact ready-to-push scope, 55 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/{README.md,
src/lib.rt,tests/differential.rs}; components/image/
{README.md,src/lib.rt,tests/differential.rs};
components/vp8/{README.md,src/lib.rt,
tests/differential.rs}; components/video/{README.md,
src/lib.rt,tests/differential.rs}; components/sbc/
{README.md,src/lib.rt,tests/differential.rs};
components/pcm/{README.md,src/lib.rt,
tests/differential.rs}; components/hid-report/
{README.md,src/lib.rt,tests/differential.rs};
components/bidi/{README.md,src/lib.rt,
tests/differential.rs}; components/tts/{README.md,
src/lib.rt,tests/differential.rs}. (tools/preflight/ is
separate local work, not in this scope; fixing its 27
reported errors remains queued within the Rattle stream
before GUID linking.) Tranche 4d progress: 6 of 9 files
done (3,339 of 8,669 lines, counting i18n's 279 already
done); remaining 3 files / 5,330 lines — mp3 1,705,
ttf 1,277, pdf 2,348. Next suggested slice: 4d slice 3,
mp3.rs (1,705) alone (pure, only an alloc import), then
ttf.rs (1,277, font_data/spin/boot-disk edges) and
pdf.rs (2,348, image/driver edges) alone; not started
here.

20 Dec 2026 (offline, tranche 4d slice 3 — other pure
engines, mp3 alone): one whole file landed as one new
component — `components/mp3` (`mp3.rs`, 1,705 lines:
MPEG-1/2/2.5 Layer III decoder, CBR/VBR, mono/stereo/
dual/joint stereo with MS and intensity in both
MPEG-1 and LSF forms, long/short/mixed/start/stop
blocks, scfsi, the bit reservoir, ID3v2 skipping,
Xing/Info and VBRI info-frame skipping,
resynchronisation over junk, probe/decode plus the
streaming Decoder iterator, self-contained polynomial
sin/cos and Newton pow helpers) — inventory figure
re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). 61 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (mp3
15/15 on hand-built zeroed and bit-crafted frames —
every sample rate and bitrate in both tables,
ID3v2/Xing/Info/VBRI fixtures, crafted side-info
granules with exact PCM sums, reservoir fixtures;
generated tests/lib.rs deleted, none remain).
Preflight (`tools/preflight/preflight.py mp3`) clean:
1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep;
none added). Verbatim line check: mp3 1,674/1,678
body lines byte-verbatim (4 non-verbatim: 3 D1,
1 D4). Boundaries: the file imports only alloc, so
no sibling, boundary or host edge and no D3 stub is
carried. Findings pinned in component README/tests,
fixes are Jeff's call: **format is fixed by the first
frame, and probe and decode can disagree** (probe
reports a skipped Xing frame's channels — Xing stereo
+ mono audio probes as 2 channels, decodes as 1 —
while the Decoder maps later mono/stereo/MPEG-2
frames onto the first decoded format, dropping the
right channel, duplicating mono, or labelling
576-sample frames with the MPEG-1 rate; probe
duration uses the first header for every frame and
its average bitrate is the truncated per-frame mean,
128+40+40 kbps probing as 69); **the confirming-sync
check rejects a genuine first frame when junk follows
it** (frame + junk + frame probes/decodes as one
frame, the second; two frames then junk keeps all
three), a lone header + junk is rejected, a single
frame at EOF is accepted unconfirmed, a truncated
tail is silently dropped; **info-frame main data
still feeds the bit reservoir** though the frame is
excluded from counts/output, and a lone Xing frame is
no stream at all; an over-reaching reservoir
back-pointer yields a whole silent frame, corrupt
Huffman/side-info decodes as loud clipped garbage,
reserved Huffman tables 4/14 decode exactly as table
0, CRC is never validated and private/copyright/
original/emphasis bits are ignored, an oversized
ID3v2 tag falls back to scanning from byte 0.
Pushed state: remote main still 87bbe46 (JS complete
+ 4c slice 1, verified earlier today); 4c slices 2
(energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe
updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth
boundary-note updates), 6 (vorbis), 7 (image), 8
(vp8, image stub removal/header/README/recipe
updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report), 4d slice 2 (bidi, tts) and this 4d
slice 3 (mp3) are local-only, saved on disk awaiting
Jeff's push approval — not retried unattended, no
server used. Cumulative exact ready-to-push scope,
58 files: README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}. (tools/preflight/ is
separate local work, not in this scope; fixing its 27
reported errors remains queued within the Rattle
stream before GUID linking.) Tranche 4d progress:
7 of 9 files done (5,044 of 8,669 lines, counting
i18n's 279 already done); remaining 2 files / 3,625
lines — ttf 1,277, pdf 2,348. Next suggested slice:
4d slice 4, ttf.rs (1,277, font_data/spin/boot-disk
edges) alone, then pdf.rs (2,348, image/driver edges)
alone; not started here.

20 Dec 2026 (offline, tranche 4d slice 4 — other pure
engines, ttf alone): one whole file landed as one new
component — `components/ttf` (`ttf.rs`, 1,277 lines:
TrueType/OpenType rasteriser for both outline
flavours, glyf quadratic simple/composite and
CFF/Type2 cubic incl. CID-keyed FDArray/FDSelect,
cmap formats 4 and 12, hmtx advances, adaptive
quadratic flattening, scanline coverage with 4x
vertical supersampling and analytic horizontal
overlap under nonzero winding, embedded-face lookup
pack-first then Latin/CJK/Arabic/Hebrew subsets,
font-pack install/status/generation, boot font-pack
paths, use_vector atlas/vector choice; hinting
ignored, CFF2/variable/colour fonts unparsed, seac
skipped, TTC first face only) — inventory figure
re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). 62 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (ttf
19/19 on hand-built glyf and CFF/Type2 fonts — table
directory, cmap 4/12, simple/composite outlines, CFF
INDEX/DICT/CharStrings, CID FDArray/FDSelect, TTC —
building the image/vp8 siblings as modules so
crate::image::unzlib resolves to the real sibling,
including a 3,000+-run truncation/single-byte-flip
sweep with no panics; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py ttf`) clean:
1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep;
none added). Verbatim line check: ttf 1,232/1,244
body lines byte-verbatim (12 non-verbatim: 5 D1,
5 D2, 1 D4, 1 D6) plus the appended D2/D3 boundary
block. Boundaries: font_data is an empty D3 stub
(the generated 2,361-line Noto subsets are not
duplicated, so embedded faces decode to nothing and
embedded_*/use_vector answer only from an installed
pack until the linking server supplies the real
data — Jeff's call), boot_disk::read_file returns
None for every path (load_font_pack_from_disk finds
nothing until the server supplies boot-disk bytes;
install_font_pack is real), spin::Mutex is a thin
std::sync::Mutex wrapper with spin's lock() shape
so every lock site is verbatim, and unzlib is the
real image sibling, not stubbed. Findings pinned in
component README/tests, fixes are Jeff's call:
**parse trusts the table directory completely** (no
sfnt magic check — a "JUNK" version renders — a
table at offset 0 counts as missing, duplicate tags
are last-wins, missing maxp/hhea read the table
count/table-record bytes as num_glyphs/num_h);
**composite scale transforms are skipped, not
applied** (a half-scale component renders full-size;
point-matching is a zero offset; nesting caps at 4
composite levels); cmap 12 is preferred over 4 and
the last subtable wins, .notdef never renders but a
gid past num_glyphs still has_glyph/advances
(hmtx-clamped) with an empty bitmap; unitsPerEm 0
gives inf advance, negative px mirrors and renders,
NaN px gives a 1x1 transparent bitmap at
(i32::MAX, i32::MAX), over the 512px raster cap the
bitmap empties but left/top stay set; CFF is ignored
when glyf+loca are present, Type2 unknown operators
clear the stack and seac ends the glyph, unknown
FDSelect format is FD 0 and FD indices clamp;
b64_decode ignores padding/invalid bytes; pack
replacement leaks the old pack and bumps the
generation only on success. Pushed state: remote
main still 87bbe46 (JS complete + 4c slice 1,
verified earlier today); 4c slices 2 (energy, rate,
alloc boundary removal), 3 (pvq, synth, energy stub
removal, alloc/rate recipe updates), 4 (opus-silk,
opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates),
6 (vorbis), 7 (image), 8 (vp8, image stub
removal/header/README/recipe updates), 9 (video),
4d slice 1 (sbc, pcm, hid-report), 4d slice 2 (bidi,
tts), 4d slice 3 (mp3) and this 4d slice 4 (ttf)
are local-only, saved on disk awaiting Jeff's push
approval — not retried unattended, no server used.
Cumulative exact ready-to-push scope, 61 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/{README.md,
src/lib.rt,tests/differential.rs}; components/image/
{README.md,src/lib.rt,tests/differential.rs};
components/vp8/{README.md,src/lib.rt,
tests/differential.rs}; components/video/{README.md,
src/lib.rt,tests/differential.rs}; components/sbc/
{README.md,src/lib.rt,tests/differential.rs};
components/pcm/{README.md,src/lib.rt,
tests/differential.rs}; components/hid-report/
{README.md,src/lib.rt,tests/differential.rs};
components/bidi/{README.md,src/lib.rt,
tests/differential.rs}; components/tts/{README.md,
src/lib.rt,tests/differential.rs}; components/mp3/
{README.md,src/lib.rt,tests/differential.rs};
components/ttf/{README.md,src/lib.rt,
tests/differential.rs}. (tools/preflight/ is
separate local work, not in this scope; fixing its
27 reported errors remains queued within the Rattle
stream before GUID linking.) Tranche 4d progress:
8 of 9 files done (6,321 of 8,669 lines, counting
i18n's 279 already done); remaining 1 file / 2,348
lines — pdf 2,348. Next suggested slice: 4d slice 5,
pdf.rs (2,348, image/driver edges) alone, which
would complete tranche 4d; not started here.

20 Dec 2026 (offline, tranche 4d slice 5 — other pure
engines, pdf alone; tranche 4d complete): one whole
file landed as one new component — `components/pdf`
(`pdf.rs`, 2,348 lines: PDF viewer core — xref sanity
check with object-scan parsing, FlateDecode stream
decoding, Tj/TJ/'/" text extraction, and page
rasterisation with paths/fills/strokes/clipping,
gray/RGB/CMYK colour, Base-14/WinAnsi/ToUnicode text,
image XObjects raw/Flate with PNG predictors,
DCTDecode JPEG, 1-bit masks, inline images, and form
XObjects, plus framebuffer entry points and the
in-source selftest) — inventory figure re-measured
exact from `~/workspace/lenaos-beta101/slice6-docs`
(md5 in the component README). 63 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (pdf
32/32 on hand-built PDFs — object-scan documents,
content streams, image/form XObjects, inline images,
a stored-block zlib stream — building the image/vp8
and ai-math siblings as modules so
crate::image::unzlib/inflate/decode_jpeg and
crate::ai_math::sqrt_f32 resolve to the real
siblings, including a 3,480-run truncation/
single-byte-flip sweep over render_page whose only
panics are the three pinned inline-image cases;
generated tests/lib.rs deleted, none remain).
Preflight (`tools/preflight/preflight.py pdf`) clean:
1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep;
none added). Verbatim line check: pdf 2,300/2,334
body lines byte-verbatim (34 non-verbatim: 13 D1,
17 D2, 1 D4, 3 D6) plus the appended D2/D3 boundary
block. Boundaries: unzlib/inflate/decode_jpeg and
sqrt_f32 are the real image/ai-math siblings, not
stubbed; the VESA framebuffer/glyph and platform
accessibility-setting edges are a D3 host stub —
driver uninitialised (render_text_page draws 0,
render_page_to_framebuffer errors), glyph bitmaps
empty (text runs advance/count but paint no ink, so
the in-source selftest is 10/11 under the stub),
prop_advance keeps the blank-glyph cell, text_scale
1, high_contrast false — until the linking display
server supplies the real edges. Findings pinned in
component README/tests, fixes are Jeff's call: **a
Contents array renders only its first stream** (the
"id gen R" triples chunking runs after the R tokens
are filtered out, so [2 0 R 3 0 R] renders object 2
only), and **crafted input can panic despite the
module doc's "never panics"** (an unterminated array
value in an inline-image dict walks past the end of
the content; nested content arrays recurse uncapped,
50,000 deep aborts the stripped-Rust process); the
xref is logged, never used, and count_pages is a
substring count (/Type /PageX counts as a page)
that disagrees with render_page; stream Length is
ignored everywhere (endstream search truncates data
containing that word, trailing CR/LF is stripped
from raw data so an image ending in a newline byte
fails to decode), duplicate object ids are
first-wins, text extraction needs no BT and counts
comment text, unsupported/lookalike filters drop
streams silently, sc/scn colour is chosen by operand
arity with cs ignored and NaN colour paints black,
the stroke brush clamps to 15px, Indexed colour
space is read as RGB, 2/4/16 bpc images are
unsupported, TIFF predictor 2 is ignored, and a
ToUnicode bfrange array destination is read as a
contiguous range with 4096+ ranges dropped whole.
Pushed state: remote main still 87bbe46 (JS complete
+ 4c slice 1, verified earlier today); 4c slices 2
(energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe
updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth
boundary-note updates), 6 (vorbis), 7 (image), 8
(vp8, image stub removal/header/README/recipe
updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report), 4d slice 2 (bidi, tts), 4d slice 3
(mp3), 4d slice 4 (ttf) and this 4d slice 5 (pdf)
are local-only, saved on disk awaiting Jeff's push
approval — not retried unattended, no server used.
Cumulative exact ready-to-push scope, 64 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 4d progress: 9 of 9 files done (8,669 of
8,669 lines, counting i18n's 279 already done) —
tranche 4d complete. Next in the conversion
inventory: tranche 5, desktop + policy (HOST-SHIM,
10 files / 12,649 lines — desktop/graphics/
login_screen and permissions/users/setup/
syscall-to-IPC/scheduler), policy cores first;
next suggested slice: permissions.rs (2,321,
capability/sandbox policy core, supervisor-adjacent)
alone; not started here.

20 Dec 2026 (offline, tranche 5 slice 1 — desktop +
policy, permissions alone; policy cores first): one
whole file landed as one new component —
`components/permissions` (`permissions.rs`, 2,321
lines: HTML app permissions and sandbox — principals
and trust tiers (first-party/store/sideloaded/web),
capability normalisation/hierarchy/danger
classification, the first-party manifest, URL/path
canonicalisation and protected paths, principal
resolution from URL (registry/catalogue store
identity, hash quarantine), HMAC-authenticated
persisted grants plus session grants, just-in-time
prompts, actor/system-broker guards, the filesystem
broker (private/collection roots, picker file grants
with allow-once grace, quotas, trash-on-modify), mail
drafts, the network broker (declared origins, LAN,
mail ports, DNS-rebinding check, rate/byte quotas,
notification rate), the settings/serial surface and
the in-source selftest) — inventory figure re-measured
exact from `~/workspace/lenaos-beta101/slice6-docs`
(md5 in the component README). 64 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests
(permissions 72/72 as one sequential main, building
the sha256 sibling as a module so
crate::sha256::hash/hmac resolve to the real sibling,
and running the in-source selftest whole, 33/33,
against the D3 host stub; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py permissions`) clean:
1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep;
none added). Verbatim line check: permissions
2,243/2,297 body lines byte-verbatim (54 non-verbatim:
8 D1, 45 D2, 1 D4) plus the appended D2/D3 boundary
block. Boundaries: sha256 hash/hmac are the real
sibling, not stubbed; spin::Mutex over
std::sync::Mutex, an in-memory boot_disk (exact-case
keys; real FAT is case-insensitive) so grant
persistence, store registry/catalogue resolution and
the file brokers run end-to-end, a settable current
user (default none = guest/serial-admin) and
millisecond clock, a deterministic non-cryptographic
RNG stub (device keys minted under it are predictable;
the real host must supply a CSPRNG), and
clear_storage_partition recorded rather than linked
to the js sibling whole for one edge — until the
linking supervisor/servers supply the real edges.
Findings pinned in component README/tests, fixes are
Jeff's call: **a file.read grant can read protected
system paths** (check_file_read has no protected
check before picker_grant, unlike write/delete, and
serial grant/import accept arbitrary capability
strings for known apps — an imported
file.read:/APPKEY.TXT makes the device key readable
through the broker), and **a session while-using
grant shadows a later persisted deny** (set_grant
Deny/Always never clears the session list that
grant_mode consults first); web origin identity
ignores the port, a port-declared network.https
origin can never satisfy check_network, leading-zero/
decimal/IPv6-link-local/sub.localhost hosts are not
"local" to check_network (the resolved-IP check is
the net), mail ports block even user navigation while
3389 is open to web pages, request() queues prompts
for never-grantable capabilities,
effective_capabilities lists grants can() refuses,
first-party can() ignores grants entirely, an empty
store code hash is trusted unchecked and an
unregistered SHEET.HTML in /APPS/ADDED resolves
first-party, compose_draft checks no capability,
network/notify stats are keyed by app_id alone and
record_network_bytes bypasses rate/quota checks,
Writer's documents.modify does not imply delete so
collection_delete refuses for the office apps,
clear_app_data removes top-level files only,
guard_user_write lets a non-admin write /APPDATA and
other users' /HOME, add-only check_file_write passes
for an existing file, capability normalisation
lowercases file paths, and a corrupt device key fails
closed with set_grant silently not persisting. Pushed
state: remote main still 87bbe46 (JS complete + 4c
slice 1, verified earlier today); 4c slices 2
(energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe
updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth
boundary-note updates), 6 (vorbis), 7 (image), 8
(vp8, image stub removal/header/README/recipe
updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report), 4d slice 2 (bidi, tts), 4d slice 3
(mp3), 4d slice 4 (ttf), 4d slice 5 (pdf) and this
tranche 5 slice 1 (permissions) are local-only, saved
on disk awaiting Jeff's push approval — not retried
unattended, no server used.
Cumulative exact ready-to-push scope, 67 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs}; components/permissions/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 5 progress: 1 of 10 files done (2,321 of
12,649 lines); remaining 9 files / 10,328 lines —
policy cores first (users, setup, syscall-to-IPC,
scheduler), then desktop/graphics/login_screen. Next
suggested slice: users/mod.rs (657 in the snapshot,
the current_user edge permissions currently stubs)
alone; not started here.

20 Dec 2026 (offline, tranche 5 slice 2 — desktop +
policy, users alone; policy cores first): one whole
file landed as one new component —
`components/users` (`users/mod.rs`, 657 lines:
multi-user accounts, authentication and sessions —
the /users.txt on-disk database read at init and
rewritten after every mutation, session privilege
mirrors for the boot-disk write policy, default
admin/user accounts, create/authenticate/login/
logout, password change, delete, admin/active
toggles, the session-guarded public API, first-boot
replace-all-with-admin, print helpers; this is the
current_user edge permissions stubbed) — inventory
figure re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). 65 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (users
70/70 as one sequential main, building the sha256
sibling as a module so crate::sha256::Sha256
resolves to the real sibling; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py users`) clean:
1 clause, 0 errors/warnings — contract-layer lint
only, not proof. No `unsafe` in the source (grep;
none added). Verbatim line check: users 635/653 body
lines byte-verbatim (18 non-verbatim: 6 D1, 11 D2,
1 D4) plus the appended D2/D3 boundary block.
Boundaries: sha256 is the real sibling, not stubbed;
spin::Mutex over std::sync::Mutex, a lazy OnceLock
mutex for the lazy_static global (call sites
verbatim), and an in-memory boot_disk (exact-case
keys; real FAT is case-insensitive) with recorded
write caller and settable write failure, so
/users.txt save/load run end-to-end — until the
linking supervisor/servers supply the real edges.
Findings pinned in component README/tests, fixes are
Jeff's call: **replace_all_with_admin has no session
check** (a logged-in normal user can replace every
account with their own admin, while every other
mutating API checks the mirrors); well-known default
admin/admin and user/user stand until setup or a
valid /users.txt; one fast SHA-256 with fixed salt
"WebbOS", hashes handed out by list_users/
current_user, no lockout; session mirrors/
current_user go stale on multi-session logout,
deleting the current user and deactivating a
logged-in user; no-session administers by design;
username '/' accepted, duplicate check before
validation; save is best-effort whole-file (failure
still Ok, ':' in home/shell drops the user at next
load); load skips uppercase-hash/malformed lines,
duplicate id last-wins, bad group ids dropped, flags
true only for "1"; groups persisted but no group API
(dead Group/map/next_group_id); session start_time
always 0; user-id reuse after replace-all;
last-admin counts inactive admins. Pushed state:
remote main still 87bbe46 (JS complete + 4c slice 1,
verified earlier today); 4c slices 2 (energy, rate,
alloc boundary removal), 3 (pvq, synth, energy stub
removal, alloc/rate recipe updates), 4 (opus-silk,
opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates),
6 (vorbis), 7 (image), 8 (vp8, image stub
removal/header/README/recipe updates), 9 (video),
4d slice 1 (sbc, pcm, hid-report), 4d slice 2 (bidi,
tts), 4d slice 3 (mp3), 4d slice 4 (ttf), 4d slice 5
(pdf), tranche 5 slice 1 (permissions) and this
tranche 5 slice 2 (users) are local-only, saved on
disk awaiting Jeff's push approval — not retried
unattended, no server used.
Cumulative exact ready-to-push scope, 70 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs};
components/permissions/{README.md,src/lib.rt,
tests/differential.rs}; components/users/{README.md,
src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 5 progress: 2 of 10 files done (2,978 of
12,649 lines); remaining 8 files / 9,671 lines —
policy cores first (setup, syscall-to-IPC,
scheduler), then desktop/graphics/login_screen. Next
suggested slice: setup/mod.rs (891 in the snapshot,
first-boot setup; the caller of
replace_all_with_admin) alone; not started here.

20 Dec 2026 (offline, tranche 5 slice 3 — desktop +
policy, setup alone; policy cores first): one whole
file landed as one new component — `components/setup`
(`setup/mod.rs`, 891 lines: first-boot setup — the
marker-based /SETUP.TXT state (Absent/Pending/Done,
unparseable treated as pending), fixed timezone-offset
table and hostname/timezone validators, the graphical
+ serial wizard (language grid first, then timezone/
hostname/admin/password/confirm, Ctrl-A/Ctrl-V/Ctrl-X
editing, Ctrl-C/Ctrl-D abort), the unskippable boot
hook, and the `setup` shell command (status/run/
reset/welcome/hostname/timezone/language); this is
the caller of replace_all_with_admin) — inventory
figure re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5 in the
component README). 66 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (setup
105/105 as one sequential main, building the real
users, sha256 and locale-catalogue siblings as
modules so crate::users::replace_all_with_admin,
crate::locale::Locale and crate::i18n::message_in
resolve to the real siblings — the wizard really
replaces the crafted default accounts on the shared
stub disk; generated tests/lib.rs deleted, none
remain). Preflight (`tools/preflight/preflight.py
setup`) clean: 1 clause, 0 errors/warnings —
contract-layer lint only, not proof. No `unsafe` in
the source (grep; none added). Verbatim line check:
setup 800/851 body lines byte-verbatim (51
non-verbatim: 5 D1, 43 D2, 1 D4, 2 D6) plus the
appended D2/D3 boundary block. Boundaries: users,
sha256 and locale-catalogue are the real siblings,
not stubbed; boot_disk re-exports the users
sibling's in-memory stub disk so /SETUP.TXT and
/users.txt share one stub disk (exact-case keys;
real FAT is case-insensitive), platform resolves
message() through the real catalogue in a settable
current locale with a settable clipboard (keyboard
layout not modelled), a recording vesa driver stub
(uninitialised by default = serial-only, settable
size, recorded texts/rects/presents, stub text
metric), a queued console getchar (empty queue
spin-loops as on hardware), a watchdog counter and
bundle2 service-state stubs — until the linking
supervisor/servers supply the real edges. Findings
pinned in component README/tests, fixes are Jeff's
call: **handle_command has no authorisation check**
(a logged-in normal user can setup reset/run and
replace every account, through the real users
sibling), and **hostname/timezone/welcome on an
Absent image write state=done with no admin**, so
the default accounts stay live and the wizard never
runs (language on Absent persists nothing); save()
newline injection via admin/hostname is obeyed by
load() (duplicate keys last-wins, state included),
run_wizard replaces all accounts before writing
state=done (failed SETUP.TXT write leaves setup
pending with defaults gone, redo recovers), load()
trusts admin/tz_offset_min unchecked and never
recomputes the offset from the timezone name,
invalid fields keep defaults silently, locale is
applied live before an abort, wizard input is
ASCII-printable only with 64-char fields (70-char
password silently truncated), '/' and bracket
usernames accepted, Tab is Enter, fixed
standard-time offsets with unknown zones at 0, and
the graphical card width underflows on screens
under 40px. Pushed state: remote main still 87bbe46
(JS complete + 4c slice 1, verified earlier today);
4c slices 2 (energy, rate, alloc boundary removal),
3 (pvq, synth, energy stub removal, alloc/rate recipe
updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth
boundary-note updates), 6 (vorbis), 7 (image), 8
(vp8, image stub removal/header/README/recipe
updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report), 4d slice 2 (bidi, tts), 4d slice 3
(mp3), 4d slice 4 (ttf), 4d slice 5 (pdf), tranche
5 slice 1 (permissions), tranche 5 slice 2 (users)
and this tranche 5 slice 3 (setup) are local-only,
saved on disk awaiting Jeff's push approval — not
retried unattended, no server used.
Cumulative exact ready-to-push scope, 73 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs};
components/permissions/{README.md,src/lib.rt,
tests/differential.rs}; components/users/{README.md,
src/lib.rt,tests/differential.rs}; components/setup/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 5 progress: 3 of 10 files done (3,869 of
12,649 lines); remaining 7 files / 8,780 lines —
policy cores first (syscall-to-IPC, scheduler), then
desktop/graphics/login_screen. Next suggested slice:
syscall/mod.rs (399 in the snapshot, the
syscall-to-IPC policy core) alone; not started here.

20 Dec 2026 (offline, tranche 5 slice 4 — desktop +
policy, syscall + scheduler; policy cores first): two
whole files landed as two new components in one job
(syscall the headline file; scheduler at 881 lines was
under the agreed small-file threshold for a second
landing) — `components/syscall` (`syscall/mod.rs`, 399
lines: the syscall-to-IPC policy core — 34 numbered
calls 0–33 plus Unknown=0xFF, repr(C) args, x86_64
SYSCALL MSR setup and naked entry carried verbatim,
handler implementing exit/write/read/getpid/gettid/
yield/sleep, everything else -1) and
`components/scheduler` (`scheduler.rs`, 881 lines:
scheduled inference jobs — every/daily/weekdays/
weekly/day-set/once specs, /JOBS.TXT tab-separated
%-escaped store, /JOBS.LOG, coalescing tick, CRUD/
run-now, `jobs` serial command; the scheduled-
inference scheduler, not the process scheduler) —
inventory figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in the
component READMEs). 68 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests (syscall
133/133 and scheduler 152/152, each one sequential
main; syscall init/MSR/naked-entry asm compile-carried
only via the test crate's naked_functions gate, never
executed; generated tests/lib.rs deleted, none
remain). Preflight (`tools/preflight/preflight.py
syscall scheduler`) clean: 2 clauses, 0
errors/warnings — contract-layer lint only, not
proof. `unsafe` is in the syscall source (MSR asm,
naked entry, raw-pointer write) and carried verbatim,
none added; scheduler has none (grep). Verbatim line
checks: syscall 375/395 body lines byte-verbatim (20
non-verbatim: 8 D1, 10 D2, 1 D4, 1 D6), scheduler
819/849 (30 non-verbatim: 4 D1, 25 D2, 1 D4), each
plus its appended D3 boundary block. Boundaries:
syscall — stub GDT selector (compile carriage only),
tid→pid thread table, settable current-thread,
recording yield/sleep; scheduler — spin::Mutex over
std::sync::Mutex, in-memory boot_disk (exact-case
keys; real FAT is case-insensitive) with recorded
write caller/settable failure/is_file, settable wall
clock, recording with_system_broker (permissions
sibling not pulled in — its broker elevates its own
stub disk, which would split this one), settable
ask_once with optional stub-induced panic — until the
linking supervisor/servers supply the real edges.
Findings pinned in component READMEs/tests, fixes are
Jeff's call: syscall — **the naked entry's argument
shuffle overwrites each source register before reading
it, so the handler receives the syscall number as
arg1/arg2/arg3 and arg4 again as arg5** (write would
be fd=1/buf=1/count=1, exit always code 0, sleep
always 13 ticks; by reading, asm never executed
here), EFER high 32 bits zeroed on enable,
**sys_exit does not exit** (print + return 0),
sys_write no pointer validation (invalid UTF-8
dropped, count still returned), sys_read always -1
yet counted in the hardcoded 7/34, no permission
check on any call, sleep ticks unbounded; scheduler —
**handle_command and every CRUD/run entry point have
no authorisation check**, **mutate-before-save** (a
failed write returns Err yet the change stands and
persists on the next save), disabled jobs run via
run-now, a panic in execute leaves RUNNING set
forever (tick included), re-anchor from run start so
long inference refires immediately, load() uncapped/
unvalidated (40 jobs, duplicate ids, relative
one-offs re-anchor), spec() panics on days bit 7 and
is unparseable for days=0/Every(0), past/+0s one-offs
enabled forever with next_run 0, Feb-31 rolls into
March, append_log writes without the system broker
and its cap can wipe a newline-free log. Pushed
state: remote main still 87bbe46 (JS complete + 4c
slice 1, verified earlier today); 4c slices 2
(energy, rate, alloc boundary removal), 3 (pvq,
synth, energy stub removal, alloc/rate recipe
updates), 4 (opus-silk, opus-silk-synth), 5
(opus-hybrid, webm, silk/silk-synth/celt-synth
boundary-note updates), 6 (vorbis), 7 (image), 8
(vp8, image stub removal/header/README/recipe
updates), 9 (video), 4d slice 1 (sbc, pcm,
hid-report), 4d slice 2 (bidi, tts), 4d slice 3
(mp3), 4d slice 4 (ttf), 4d slice 5 (pdf), tranche 5
slice 1 (permissions), slice 2 (users), slice 3
(setup) and this slice 4 (syscall, scheduler) are
local-only, saved on disk awaiting Jeff's push
approval — not retried unattended, no server used.
Cumulative exact ready-to-push scope, 79 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs};
components/permissions/{README.md,src/lib.rt,
tests/differential.rs}; components/users/{README.md,
src/lib.rt,tests/differential.rs}; components/setup/
{README.md,src/lib.rt,tests/differential.rs};
components/syscall/{README.md,src/lib.rt,
tests/differential.rs}; components/scheduler/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 5 progress: 5 of 10 files done (5,149 of
12,649 lines); remaining 5 files / 7,500 lines by
the inventory arithmetic — policy cores done, now
desktop/graphics/login_screen (re-measure each file
against the snapshot as it lands; the desktop files
have grown since the inventory). Next suggested
slice: graphics/mod.rs (430 in the snapshot) alone;
not started here.

20 Dec 2026 (offline, tranche 5 slice 5 — desktop +
policy, graphics + login-screen; policy cores done):
two whole files landed as two new components in one
job (graphics the headline file; login_screen at 613
lines was under the agreed small-file threshold for a
second landing) — `components/graphics`
(`graphics/mod.rs`, 430 lines: the software
GraphicsContext canvas — lazy pixel allocation,
shapes, Bresenham line/circle, blit, 8x8 bitmap
text, the global 1024x768 context, TK2-38 print_info
against the live VESA mode, colour utilities) and
`components/login-screen` (`login_screen.rs`, 613
lines: the pixel login card — wallpaper-or-flat
background, backbuffer draw with direct field
repaint, bullets, TK-13 error strip, Tab/Enter/
Ctrl-A/C/X/V/Escape/Backspace handling,
attempt_login through the desktop edge) — inventory
figures re-measured exact from
`~/workspace/lenaos-beta101/slice6-docs` (md5s in the
component READMEs; neither file has grown since the
inventory — the growth is in the desktop/ files
still to land, see below). 70 components now under
`components/`. All UNVERIFIED as Rattle; bodies
verified by stripped-Rust differential tests
(graphics 72/72 and login-screen 78/78, each one
sequential main; the riscv64 flat-background branch
of login draw is carried verbatim, not exercised on
the x86_64 test host; generated tests/lib.rs
deleted, none remain). Preflight
(`tools/preflight/preflight.py graphics
login-screen`) clean: 2 clauses, 0 errors/warnings —
contract-layer lint only, not proof. No `unsafe` in
either source (grep; the graphics Framebuffer raw
pointer is a field only, never dereferenced), none
added. Verbatim line checks: graphics 416/426 body
lines byte-verbatim (10 non-verbatim: 2 D1, 7 D2,
1 D4), login-screen 587/608 (21 non-verbatim: 3 D1,
17 D2, 1 D4), each plus its appended D3 boundary
block. Boundaries: graphics — spin::Mutex over
std::sync::Mutex, settable VESA info stub for
print_info (no drawing reaches it, as in the
source); login-screen — spin::Mutex, recording VESA
driver (frame/clear/rect/text/present recorded,
settable size/initialised), settable wallpaper draw,
message() returning the key itself (real catalogue
localises), settable clipboard, recording
desktop::login with settable verdict (desktop/mod.rs
not converted yet — next slice; users::login behind
it already translated) — until the linking
supervisor/servers supply the real edges. Findings
pinned in component READMEs/tests, fixes are Jeff's
call: graphics — **colors::rgb/rgba and the RED/
BLUE/YELLOW/CYAN constants pack red and blue in the
opposite bytes to the VESA driver and login palette**
(internally consistent ABGR; latent, the canvas is
never presented in the snapshot), **width*height is
u32 arithmetic** (65536x65536 allocates 0 pixels and
set_pixel panics), Framebuffer/FramebufferInfo dead
types, blit overwrites with 0 from an uninitialised
source, draw_rect w/h=0 draws outside the nominal
rect, unknown/non-ASCII/newline glyphs are solid
blocks, context() clones the whole buffer, init/
set_context discard silently; login-screen — **no
attempt limit, lockout or delay in this file** (20
wrong guesses all reach the desktop edge), **a
successful login leaves username and password in the
global until the next show()** (hide clears nothing;
by reading), Ctrl-X clears the password without
copying, Enter carries a Ctrl-A selection from
username into password, Escape leaves the error
standing, printable/paste clear the error even on
the Button, show_password/cursor_position dead
state, gradient/logo/input/button helpers dead code
(BG_BOTTOM unused live), ASCII-only 32-char fields,
username untrimmed. Pushed state: remote main still
87bbe46 (JS complete + 4c slice 1, verified earlier
today); 4c slices 2 (energy, rate, alloc boundary
removal), 3 (pvq, synth, energy stub removal,
alloc/rate recipe updates), 4 (opus-silk,
opus-silk-synth), 5 (opus-hybrid, webm,
silk/silk-synth/celt-synth boundary-note updates),
6 (vorbis), 7 (image), 8 (vp8, image stub
removal/header/README/recipe updates), 9 (video),
4d slice 1 (sbc, pcm, hid-report), 4d slice 2
(bidi, tts), 4d slice 3 (mp3), 4d slice 4 (ttf),
4d slice 5 (pdf), tranche 5 slice 1 (permissions),
slice 2 (users), slice 3 (setup), slice 4 (syscall,
scheduler) and this slice 5 (graphics,
login-screen) are local-only, saved on disk awaiting
Jeff's push approval — not retried unattended, no
server used.
Cumulative exact ready-to-push scope, 85 files:
README.md;
components/opus-celt-energy/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-rate/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-alloc/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-celt-pvq/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-celt-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-silk/
{README.md,src/lib.rt,tests/differential.rs};
components/opus-silk-synth/{README.md,src/lib.rt,
tests/differential.rs}; components/opus-hybrid/
{README.md,src/lib.rt,tests/differential.rs};
components/webm/{README.md,src/lib.rt,
tests/differential.rs}; components/vorbis/
{README.md,src/lib.rt,tests/differential.rs};
components/image/{README.md,src/lib.rt,
tests/differential.rs}; components/vp8/{README.md,
src/lib.rt,tests/differential.rs}; components/video/
{README.md,src/lib.rt,tests/differential.rs};
components/sbc/{README.md,src/lib.rt,
tests/differential.rs}; components/pcm/{README.md,
src/lib.rt,tests/differential.rs};
components/hid-report/{README.md,src/lib.rt,
tests/differential.rs}; components/bidi/{README.md,
src/lib.rt,tests/differential.rs}; components/tts/
{README.md,src/lib.rt,tests/differential.rs};
components/mp3/{README.md,src/lib.rt,
tests/differential.rs}; components/ttf/{README.md,
src/lib.rt,tests/differential.rs}; components/pdf/
{README.md,src/lib.rt,tests/differential.rs};
components/permissions/{README.md,src/lib.rt,
tests/differential.rs}; components/users/{README.md,
src/lib.rt,tests/differential.rs}; components/setup/
{README.md,src/lib.rt,tests/differential.rs};
components/syscall/{README.md,src/lib.rt,
tests/differential.rs}; components/scheduler/
{README.md,src/lib.rt,tests/differential.rs};
components/graphics/{README.md,src/lib.rt,
tests/differential.rs}; components/login-screen/
{README.md,src/lib.rt,tests/differential.rs}.
(tools/preflight/ is separate local work, not in this
scope; fixing its 27 reported errors remains queued
within the Rattle stream before GUID linking.)
Tranche 5 progress: 7 of 10 files done (6,192 of
12,649 lines by inventory); remaining 3 files /
6,457 lines by the inventory arithmetic — the
desktop/ trio (mod, apps, ui; embedded_icons is
generated data, not in the tranche). Re-measured
against the snapshot those three are now 1,529 +
1,216 + 6,284 = 9,029 lines, so the desktop files
have grown by 2,192 lines since the inventory and
the tranche will land nearer 15,221 lines than
12,649. Next suggested slice: desktop/mod.rs
(1,529 re-measured, the desktop manager behind the
login-screen boundary stub) alone; not started here.

Tranche 5 slices 6-7 (20 Dec 2026, Jeff explicit
go-ahead 17:52): desktop/mod.rs converted as
components/desktop (1,529 source lines; differential
40/40; preflight clean) and desktop/apps.rs as
components/desktop-apps (1,216 source lines;
differential 60/60; preflight clean). Findings pinned:
HTML login page still prints default admin/admin and
user/user hints; desktop HTML unescaped interpolation
and no window elements rendered; logout makes no
users-edge logout call; hosted JS postMessage '*',
iframe allow-scripts+allow-same-origin, innerHTML
lists, http default. Apps: terminal embedded .. not
normalised, kill absent PID reported killed, user
manager no admin check in file, add-user password
retained on validation failure, PNG encoder unchecked
pixel length, draw_line_px dead. Pushed state: remote
main 59c6a23 (verified 20 Dec); tranche 4d slices 4-5
(ttf, pdf), tranche 5 slices 1-7 (permissions, users,
setup, syscall, scheduler, graphics, login-screen,
desktop, desktop-apps) local-only awaiting push
approval. Remaining tranche 5: desktop/ui.rs.

Tranche 5 slice 8 (20 Dec 2026): desktop/ui.rs
converted whole as components/desktop-ui (6,284
source lines, 5,970/6,276 body lines byte-verbatim;
differential 80/80; preflight clean). Findings pinned:
one app window only, opening another app discards
current app state; is_active always true; update_mouse
unclamped; dead palette/cursor/background/icon/close
helpers; dock label truncation; browser window overlaps
dock row; permission Escape is remembered Deny and
Enter cannot approve; pressed_keys no dedup/cap.
Tranche 5 desktop trio complete. Component count 73.

First pass complete (20 Dec 2026, Jeff: "just want rattle 1st
pass to be done now"): tranches 6-8 converted whole-file as
47 new components (platform/services, bundle2, install/ota/
testing, network protocol logic, browser session/render, AI
orchestration, HTTP/TLS/socket/RNG and FS host edges), taking
the tree to 120 components and 224,191 .rt lines. That is
100% of the 179,670-line convertible inventory by tranche
coverage (the .rt total exceeds it because host-boundary blocks
and duplicated dependency helpers are counted in .rt lines).
New-slice differential tests: 1,837 checks, all passing as
stripped Rust. Preflight over all 120 components: 590 clauses,
0 errors, 0 warnings (the previous 27 errors / 9 warnings were
fixed in this pass: specs/Lib.antt added where specs.* was
undefined, string-literal clauses rewritten as byte lists /
lengths, bare variants qualified). Findings are pinned in each
component README, not fixed. Everything remains UNVERIFIED as
Rattle: not compiled or proved, no server used. Next steps are
GUID linking, then app isolation, per Jeff's queue; the proved
build waits for the later 32 GiB session.

## Stream divergence from 1.1 (22 Dec 2026)

The 1.0 releases stay single-threaded in both streams: LenaOS (native)
and LenaOS/Rattle (userspace on Linux, formally proved 124/124
components, 117/117 real) remain in lockstep there.

From 1.1 the streams diverge. Multithreading/SMP and the other 1.1
work land in **LenaOS only**, not LenaOS/Rattle. Why: Rattle targets
x86-64 Linux userspace with sequential component contracts; proving
concurrent code would change the single-writer assumptions behind the
124/124 census and cost an estimated 60-160 rented server-hours
(about EUR 25-70 excl. VAT in Finland) and 6-12 weeks elapsed to
restore 100% for the expanded 1.1 list. New 1.1 areas still get GUIDs
for traceability, marked **not mirrored in LenaOS/Rattle**.

A Rattle-only microkernel (booting without Linux) is a long-term idea,
not current work. Options costed 22 Dec 2026, proof compute only:
outside the census EUR 5-15; a fully proved own kernel EUR 120-600
and 6-18 months; contract-specification middle path EUR 20-60,
4-10 weeks. It needs traction and income first; until then it is not
realistic, and a proved Linux kernel from Anthropic would change the
calculation. Two streams until a microkernel solution is possible.
