# bidi — bidirectional text + Arabic shaping

**PROVED 21 Dec 2026 (round 13): `//bidi/proved:bidi` and
`//bidi:bidi` both build successfully on the Rattle VM.**
Census-13 errors (shape_arabic, resolve closures, resolve,
visual_order_line, visual_atom_order, atom_class tactic goals)
were fixed without weakening or stubbing: counted neighbour
and W5 ET scans with checked `get` instead of open-ended
while/indexing closures, checked `get_mut(start..i)` run
reversal/assignment instead of slice indexing, saturating
level arithmetic (stack caps levels at 125, so reachable
behaviour is identical; no reachable overflow bug was found),
explicit scans instead of `any` closures (unproved char-cast
goal), and `#[total]` on pure class_of/joining/is_control so
atom_class totality follows. The same body changes were
mirrored to LenaOS `kernel/src/common/drivers/vesa/bidi.rs`
in ~/workspace/lenaos-bugfix (not pushed). Differential
tests re-run 13/13 against both the Rattle source
(contract-stripped) and the LenaOS Rust copy. Converted
offline originally; proof on the VM.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 13/13 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-worked UAX #9 cases (embedded Hebrew, numbers in RTL,
mirroring, explicit controls, atoms) and Arabic presentation
forms (alsalam, lam-alef, marks, tatweel, ZWNJ/ZWJ). The
preflight checker (`tools/preflight/preflight.py bidi tts`)
passes clean for this component (1 clause, 0 errors/warnings) —
a contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline findings: the documented approximations are real, and
joining controls leak into the output.** Isolates are treated as
embeddings, FSI takes the paragraph direction rather than the
first strong ahead, and neutral resolution across an isolate
boundary is approximated (all source-documented). Arabic letters
outside the 36-row forms table (e.g. U+067E peh, Persian/Urdu
extras) keep their base glyph unshaped though they join-count for
neighbours, and a lam-alef pair split by a vowel mark does not
ligature. ZWNJ/ZWJ are kept in visual output — only bidi
controls/marks are hidden — so joining controls reach the
renderer as codepoints. `has_rtl` counts a lone RLM as RTL
content; `atom_class` returns the first strong class, so "1a" is
L not number; `visual_atom_order` maps any class byte other than
0/1/2 to neutral; the embedding stack caps at 64 entries / level
125 and deeper controls are silently ignored. Fixing any of this
is a LenaOS source change for Jeff to commission; the translation
is verbatim.

A bounded UAX #9 implementation for one line at a time:
strong/weak/neutral resolution (W1–W7, N1/N2), implicit levels
(I1/I2), visual reordering (L2), bracket mirroring at odd levels,
explicit embeddings/overrides (LRE/RLE/LRO/RLO/PDF) and isolates
(LRI/RLI/FSI/PDI), Arabic shaping to Presentation Forms-B with
lam-alef ligatures, plus atom-level ordering for inline layout.
No GSUB/GPOS; line breaking is the caller's job.

Tranche 4d slice 2 (20 Dec 2026), bidi.rs + tts.rs each whole as
its own component — the next small pure pair in tranche 4d (other
pure engines). A Rattle userspace library for LenaOS in userspace
within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/drivers/vesa/bidi.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  647 lines, md5 `e23954fb23e1ae3052b97c78c2421141`
  (inventory figure 647 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 617 of
  the 622 body lines (26–647) are byte-verbatim in
  `src/lib.rt`, the other 5 documented non-verbatim
  (3 D1, 1 D2, 1 D4), plus the appended D5 table. The module
  doc (1–24) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` on the String/Vec imports
  and the one `alloc::vec!` site. D2/D5 boundary:
  `use super::arabic_forms::ARABIC_FORMS;` replaced by a comment
  and the generated table (`arabic_forms.rs`, 41 lines, md5
  `b56d13511c3c9b126c38e70e82ca6968`) duplicated verbatim at the
  end of `src/lib.rt`, so shaping is real, not stubbed; reconcile
  with a canonical arabic-forms component if one lands, and
  layout's identity `shape_arabic` stub can now use this sibling
  (not done in this slice). D4 an `ensures` on `atom_class`
  (result at most 3) plus `#[total]`. (D3/D6 unused.)

## Limits and bugs preserved (honest list)

- Isolates-as-embeddings, FSI by paragraph direction, neutral
  resolution across isolates approximated; no GSUB/GPOS.
- Letters outside the forms table unshaped; lam-alef split by a
  vowel mark not ligatured.
- ZWNJ/ZWJ kept in visual output; lone RLM counts as RTL;
  atom_class first-strong wins; unknown atom bytes neutral;
  embedding stack/level caps silent.

## Files

- `src/lib.rt` — the translation (763 lines).
- `tests/differential.rs` — 13 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
