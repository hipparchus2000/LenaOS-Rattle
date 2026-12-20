# LenaOS-Rattle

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
