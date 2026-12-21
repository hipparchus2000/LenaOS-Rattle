# ai-stream — streamed GGUF tensor reads and cache

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **54/54 passed 21 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-stream`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/stream.rs`, 322 lines, md5
`39f88ad4806b2407b684173fcd178c49`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (22 lines) summarised here/in the
lib.rt header, not carried. 289 of 300 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (in-memory FS/PagedFile, free-heap and watchdog boundaries, and a gguf boundary mirror (types, ggml_block table, scripted parse); the real GGUF parser is components/gguf),
D4 ensures on heap_free (result >= 0).

## Round-20 proved-log fixes (21 Dec 2026, local, unproved)

First proved build reported 5 errors: fold's tail loop
is `loop-k-then-tail-gt0`, not `loop-k-2`;
`length now.data.now` → `length now.data` (Vec field);
the host PagedFile given is
`host-fs-fat32-impl-PagedFile-read_exact` (fat32
segment was missing; its invariant now reads
`got ≤ length buf.old`, &mut slice current list).
`stream_tensor` had unprovable `page[..n]` and
`off ≤ size` goals because `read_tensor` has no
ensures bounding n: n is clamped to the page and off
to size (no-ops for the real read_tensor, which
honours want = min(buf.len(), size - offset)).
Host `get_u32` masks before the checked cast, same
value as Rust's truncating cast (as components/gguf
already does). Fold invariants now state
words * 8 ≤ len and len = words * 8 + tail. No
contract weakened; differential unchanged.

## Findings pinned, not fixed

- Short tensor read returns n < want with no error; fully past EOF is TensorTruncated; zero-size tensor read returns 0; zero-length cached_range at end returns Some(&[]); offset overflow is checked to TensorTruncated.
- From<FsError>: NotFound stays NotFound, everything else becomes Io.
- Cache budget exact-fit works; a second load_cache(0) returns true once cached; watchdog is kicked during cache load; ByteSource skip/read past EOF is GgufError::Truncated.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 54 checks, strip recipe in header.
