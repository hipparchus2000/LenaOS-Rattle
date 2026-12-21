# tts — formant speech synthesis

**PROVED round 27 (21 Dec 2026): `bazel build //tts/proved:tts`
EXIT=0 on the VM (lena-float tree; ai-math proved dep).
Differential 13/13, preflight clean (5 clauses).**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the ai-math
sibling built as a module): 10/10 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, on hand-worked
phoneme/pause/stress vectors, number expansion, panic pins, and
exact synthesis sample counts. The preflight checker
(`tools/preflight/preflight.py bidi tts`) passes clean for this
component (1 clause, 0 errors/warnings) — a contract-layer lint,
not proof. That proves the translated bodies behave as the
vectors expect — including the finding pins below; it proves
nothing about the Rattle contracts.

**Headline finding FIXED round 27: `phonemise` panicked on
non-ASCII letters** (unused `let rest = &word[i..]` byte slice
in the word scanner; "café", Arabic, lone "£"). Removed on
both sides: ASCII letters phonemise, non-ASCII bytes are
skipped (Arabic/lone £ give no phonemes). Also strip_suffix/
strip_prefix/digit_word replacing slice/index sites, literal
float bounds + bounded casts in the synth (PCM bit-identical,
FNV-pinned), saturating total/idx. Regression:
LenaOS tests/rattle_r27_tts_host_test.rs (6/6). Unparseable numbers vanish
silently: a 23-digit integer (u64 overflow), "1.2.3", and the
digits in "123abc"/"abc123" produce no phonemes at all; commas
anywhere are ignored ("1,00" is a hundred), ".5" and "5." both
read as plain "five", a trillion reads "thousand billion", and
ordinal suffixes are unchecked ("2th" is "second", "5st" is
"fifth"). Money reads the fraction then the unit with no
pence/cents. Pauses stack: comma plus word gap is 4 SIL (the
module doc says comma = 3), each full stop is 5, so an ellipsis
is 15 SIL. Stress is the first vowel of every word except short
exception words, so each number word and longer function words
are stressed ("one" is not, "hundred" and "what" are); the
exception table has duplicate live/weather entries (first wins,
identical). `synthesise` peak-normalises every non-empty
utterance to exactly 24000 however short or quiet, and output is
deterministic (fixed noise seed). Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is verbatim.

Two halves: `phonemise` (compact English letter-to-sound rules,
213-entry exception dictionary, number/ordinal/currency/percent
expansion, punctuation pauses, crude stress) and `synthesise`
(Klatt-style cascade formant synth — glottal source through three
resonators, parallel fricative noise, plosive closures/bursts,
F0 declination, stress accents, question rise) at 22050 Hz mono.
Appliance speech, not literature.

Tranche 4d slice 2 (20 Dec 2026), bidi.rs + tts.rs each whole as
its own component — the next small pure pair in tranche 4d (other
pure engines). A Rattle userspace library for LenaOS in userspace
within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/drivers/audio/tts.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  844 lines, md5 `a9674f3686b8e82c7297c3f732c679d7`
  (inventory figure 844 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 824 of
  the 829 body lines (16–844) are byte-verbatim in
  `src/lib.rt`, the other 5 documented non-verbatim
  (3 D1, 1 D2, 1 D4). The module doc (1–14) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the String/ToString and
  Vec imports and the one `alloc::vec!` site. D2 boundary:
  `crate::ai::math::` → `crate::ai_math::` for
  `exp_f32`/`sin_cos_f32` (the real sibling component, not a
  stub). D4 an `ensures` on `is_vowel` ('a' is a vowel) plus
  `#[total]`. (D3/D5/D6 unused: nothing stubbed or duplicated —
  piper's D5 copy of this phonemise chain can now be reconciled
  with this canonical component, not done in this slice.)

## Limits and bugs preserved (honest list)

- Non-ASCII letter panic (see headline); unparseable numbers
  vanish; loose comma/point/ordinal parsing; trillion wording.
- Money fraction-then-unit, no pence/cents; pauses stack;
  stress per word with the short-exception carve-out only.
- Peak normalisation to exactly 24000 for any non-empty
  utterance; empty/punctuation-only text is 0 samples;
  deterministic fixed-seed noise.

## Files

- `src/lib.rt` — the translation (round 27 proved).
- `specs/Lib.antt` — fin_le float vocabulary (round 27).
- `tests/differential.rs` — 13 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
