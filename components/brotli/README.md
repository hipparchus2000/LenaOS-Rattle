# brotli — Brotli decompressor (RFC 7932)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **10/10 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py brotli`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/http/brotli.rs`, 825 lines, md5
`115d9cace71f2171d566ab5f51806716`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
783 of 786 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Only the dictionary/transforms are boundaries (empty, see findings). Test vectors generated with the reference encoder (Python brotli) over dictionary-free inputs, embedded as hex.

## Findings pinned, not fixed

- The static dictionary is a boundary and empty in this
  component (brotli_dict.rs was not in the slice): any stream
  using dictionary references panics on the dictionary slice
  instead of returning an error, until the dictionary is
  converted/linked. Differential vectors therefore avoid
  dictionary references.
- `dictionary_word` appends to the output before the
  meta-block end check (the error is still returned and the
  output discarded). Output cap is checked per meta-block
  before decoding; trailing garbage and nonzero padding are
  rejected.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 10 checks, strip recipe in header.
