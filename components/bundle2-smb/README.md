# bundle2-smb — SMB2/3 file share server

**UNVERIFIED — round 34 fix iteration 2 (21 Dec 2026):
attempt 1 on the VM failed with 22 tactic errors,
attempt 2 with 1 (with_file FnOnce precondition);
fixes below applied locally, not yet re-proved.**
Differential tests
against contract-stripped Rust: **120/120 passed** (was
21/21). LenaOS host regression
`tests/rattle_round34_smb_host_test.rs` in lenaos-bugfix:
**120/120 passed**; the same suite run pre-fix was
**46 pass / 70 fail**, every failure a bug fixed this
round (a few cascaded from earlier failures). Preflight
(`tools/preflight/preflight.py bundle2-smb`): PASS,
3 clauses, 0 errors, 0 warnings — contract lint only,
not proof. No kernel cargo check run (coordinator's
step); host test compiles the real module with stubs.

Source: `kernel/src/common/bundle2/smb.rs` in
`~/workspace/lenaos-bugfix`, GUID link
`2893322d-361a-5996-b55f-e5d6b308de0d` mirrored both
sides; the two copies are identical modulo D1 alloc→std,
D2 crate/super/spin→host boundaries, D3 appended host
block (in-memory FS/net, recording drivers, deterministic
crypto stubs), D4 ensures clauses (`valid_root`,
`valid_share_name`, `test_conn`; state/IO functions are
`#[unconfined]`, counted/bounded loops and checked
arithmetic throughout). No clause weakened — the single
pre-existing clause is unchanged, two were added.

## Round 34 bug fixes (proved pre-fix, fixed both sides)

- **No session/tree gating at all**: a fresh connection
  could tree-connect/create/read/write; header
  session/tree ids were never read; CREATE on IPC$
  opened share files; open-file ids were global and
  sequential, so any connection could read/write/close
  another's handle; logoff/tree-disconnect/disconnect
  leaked handles and delete-on-close never fired. Now:
  command-class gating with header-id checks (related
  compounds may inherit with id 0), per-session/tree
  handle ownership, cleanup (flush + delete-on-close)
  on logoff, tree disconnect/switch, disable and
  connection death, file ops only on the disk tree.
- **Parser aliasing**: bogus offset/length fields
  silently became empty buffers — CREATE opened the
  share root, QUERY_DIRECTORY listed "*", SET_INFO
  FileEndOfFile truncated the file to 0. Odd-length and
  unpaired-surrogate UTF-16 was lossy-truncated.
  StructureSize fields and SET_INFO InfoType were
  unchecked; buffers could overlap the fixed structure.
  Now strict `body_slice` (offset ≥ fixed structure,
  checked end), strict UTF-16, exact StructureSizes,
  exact SET_INFO buffer sizes per class.
- **Overflow**: WRITE offset+length overflowed past the
  16 MiB cap check (panic in debug, wrap in release);
  zero-length write past EOF extended the file;
  `filetime_now` overflowed on a bogus wall clock;
  session/file id and request counters wrapped (id reuse
  = handle aliasing). All checked/saturating; id
  allocation fails at the top instead of wrapping.
- **Access masks**: read on a write-only handle,
  truncate/rename/delete-disposition on a read handle,
  FILE_DELETE_ON_CLOSE without DELETE access, supersede
  with read-only desired access, rename overwriting an
  existing file without ReplaceIfExists, and writes
  still allowed after the share was made read-only.
  Now granted readable/writable/deletable are stored per
  handle and enforced; read-only is re-checked on every
  mutation including CLOSE/FLUSH; QUERY_INFO reports the
  granted mask instead of blanket full access.
- **Path/config confinement**: `resolve_path` accepted
  trailing dot/space segments (".. " alias), control/
  NUL/wildcard/reserved device names and unbounded
  segment/path lengths; an empty or ".."-containing
  configured root escaped the share (empty root = whole
  disk); root=/ leaked system files on **read** (only
  writes were policy-checked) and listed them. Now
  segment/root/share validation with config fallback to
  /SHARE + LENAOS, and `is_system_path` denied on
  create/rename and filtered from listings.
- **Tree path**: bare "LENAOS", trailing slash and
  "LENAOS$$$" all matched by last component; the raw
  client path was logged (log forging). Now exactly
  `\\server\share`, IPC$ exact, raw path never logged.
- **Negotiate/session downgrade**: truncated dialect
  lists accepted, signing-required clients silently
  downgraded to unsigned guest, re-negotiation and
  any-token re-auth on an established session succeeded,
  NTLM type was one byte with no minimum message size,
  PreviousSessionId ignored. All strict now; re-auth
  restarts the challenge dance.
- **Compound/framing**: chains executed before
  validation (unaligned/overshooting NextCommand,
  unbounded count, partial side effects on a malformed
  tail); poll accepted raw unframed SMB magic and any
  NetBIOS type byte with an unbounded connection
  buffer; response framing truncated lengths past
  16 MiB. Now whole-chain pre-validation (≤16, aligned,
  in-frame) before any execution, strict NetBIOS
  framing with buffer cap and connection kill, oversize
  responses drop the connection instead of truncating.
- **Directory/wildcard DoS**: `wildcard_match` was
  exponential recursion; QUERY_DIRECTORY ignored
  OutputBufferLength and returned the whole directory.
  Now iterative single-star backtracking, pattern cap,
  output-buffer pagination advancing the cursor only
  for entries returned, name scan capped at 4096.
- **Resource/reporting**: open handles unbounded (each
  buffering up to 16 MiB) — capped at 64 handles /
  64 MiB buffered; `start_listening` ignored bind
  failure and never retried; FLUSH/CLOSE reported
  success on unknown handles and failed flushes;
  supersede truncation was not written through until
  close. All fixed.

## Findings pinned, not fixed (policy limits)

- Guest session, no signing/encryption (capabilities=0),
  dialect capped at 3.0.2 (3.1.1 declined): trusted-LAN
  only, stated in the header. Read-only is the default;
  writable must be explicit. Credentials are not checked
  by design — gating above is session consistency and
  handle ownership, not authentication.
- Open files are buffered whole in RAM (16 MiB cap) and
  written through on WRITE/CLOSE; two clients editing
  one file have no coherence or locking beyond that.
  QUERY_DIRECTORY still reads each listed file whole to
  learn its size (no metadata API at the FS boundary),
  so a directory of large files is expensive to list.
- resolve_path confinement is lexical: a symlink-like
  alias on the boot disk (if the FS ever grows one) is
  not resolved here.
- Wall-clock fallback is a fixed 2026-01-01 when no
  clock is set, so file timestamps can go backwards
  across boots.
- Compound cap 16 and frame cap 2 MiB: a client
  pipelining more than one large frame into a single
  poll buffer can be dropped; MaxTransact/Read/Write
  remain 1 MiB as advertised.
- Proof risk: most of the component is `#[unconfined]`
  state/IO code; the three ensures clauses are on small
  pure functions. Host-stub closure/map goals are the
  likeliest first-attempt failures.

## Files
- `src/lib.rt` — translation + host boundary block.
- `proofs/Lib.antt` — auto tactic.
- `proofs/Invariants.antt` — host hex_decode loop
  invariant (proved bundle2-wireguard form verbatim).

## Round 34 attempt 2 (22 tactic errors, no clause weakened)

All 22 failing functions addressed by simplification /
checked arithmetic, mirrored in LenaOS `smb.rs` for the
core (host block is Rattle-only): `body_slice` rejects
off < 64 + `checked_sub`; `from_utf16le` closure uses
`first()`/`get(1)`; `valid_root` uses `get(1..)`;
`wildcard_match` all increments `saturating_add`;
length casts in `ntlm_challenge`/`negotiate`/
`session_response`/`dir_entry`/`fs_info` are
`try_from(..).unwrap_or(MAX)` (+ saturating
info_offset, constant offsets literal);
`process_message` slices via `get(..).unwrap_or(&[])`,
`checked_add(64)` chain bound, saturating enumerate;
`query_directory` checked payload sum + saturating
cursor/enumerate; `with_file` direct `f(file)` call
instead of `.map(f)` (FnOnce pre goal). Host stubs
copied from proved bundle2-wireguard forms:
saturating DHCP/ensure_network/timer counters,
`ConnectionId` seq % 65536, counted `hex_decode`
while loop + Invariants.antt, counted `b64_encode`
with masked indices, masked `b64_decode` byte casts,
`tcp_recv_available` min-clamp + saturating total,
counted `fill_bytes`, `fake_hash` modulo-reduced
indices (value-identical). The 3 ensures clauses are
unchanged. Re-run: differential 120/120, LenaOS host
regression 120/120, preflight PASS (3 clauses,
0 errors/warnings); generated `tests/lib.rs` deleted.
Residual proof risk: `with_file` direct-call pre,
`get(1..)` on str, and saturating-loop termination
shapes are first attempts in this component.
- `tests/differential.rs` — 120 checks, strip recipe in
  header (generated `tests/lib.rs` deleted after run).

## Round 34 fix iteration 2 (attempt 2: 1 error, no clause weakened)

Sole remaining goal was `with_file`'s `f-requires`:
calling a generic `FnOnce` whose precondition is unknown.
Fixed with the proved backup/scheduler/cookies idiom —
callback bound `F: FnOnce(&mut OpenFile) -> T + Drop +
Unconditional` (generic-param form, Rattle-only; LenaOS
signature unchanged) — which requires every caller
closure to have no preconditions. The five trivial
closures (flush, query-info tuple, set-info tuple,
delete-on-close, rename) already were total; the three
that relied on caller checks were made manifestly total,
mirrored in LenaOS `smb.rs`, behaviour unchanged on every
reachable path: read uses `saturating_add` +
`data.get(start..end).unwrap_or(&[])`; write re-checks
`end <= MAX_FILE && end >= offset && end - offset ==
data.len()` (unreachable guard, `STATUS_INVALID_PARAMETER`)
and copies via `get_mut(start..end)` with a length check
instead of indexing; truncate re-checks
`new_size <= MAX_FILE` (unreachable, returns false).
Differential strip recipe now also removes
` + Unconditional`. Re-run: differential **120/120**,
LenaOS host regression **120/120**, preflight PASS
(3 clauses, 0 errors/warnings); generated `tests/lib.rs`
deleted. The 3 ensures clauses are unchanged. Residual
proof risk: whether the tactic accepts the write/truncate
closures as unconditional (guards are in-body, so their
preconditions should be empty) — first attempt in this
component; fallback if it cascades is inlining `with_file`
at its 8 call sites.
