**PROVED round 35 attempt 3, 21 Dec 2026 — proved build exit 0 on VM.**

# bluetooth — Bluetooth Classic A2DP stack (HCI/L2CAP/SDP/AVDTP/AVRCP)

**UNVERIFIED — round 35 attempt 3 (21 Dec 2026), from
the attempt-2 log (4 errors): not proved with Rattle
(no VM).** (1) IO: selftest's `check` helper is now
`#[unconfined]` (its `println!` was the error; caller
`selftest` already was). (2) `sdp_attr_pairs`
overflow_add-pair: the `pair + 1 < pairs.len()` bound
is false abstractly in the loop context (pair only
known < 2^64), so the bound is now
`pair < pairs.len().saturating_sub(1)`, elements are
read with `get(..).copied().ok_or(..)` and the step
is `saturating_add(2)` — same pairs visited, no
index/arithmetic goal left, the ok_or errors
unreachable under the bound. (3) `selftest`
index-requires on `pkt[..2]`/`pkt[2..]`:
`hci_command` has no length contract, so the split
feeds use `pkt.get(..2).unwrap_or(&[])` /
`pkt.get(2..).unwrap_or(&[])` (appstore idiom; a
short packet now fails the check honestly instead of
panicking). (4) `action` closure cast-v: the tone
`(s * 12000.0) as i16` is an exact-conversion goal,
false for fractional s however tight the guard, so
it is extracted to `tone_sample_value` (small
context, out of the closure) truncating via
`trunc_i64` from the IEEE bits (sbc/pcm pattern,
bit-identical on the guarded range; out-of-guard/NaN
still 0). All semantic changes mirrored in LenaOS
`bluetooth.rs`; `#[unconfined]` is Rattle-only (D4).
No clause weakened, no invariant/tactic answer
needed (loop labels unchanged). Differential:
**90/90 passed** (2 new SDP pair-loop boundary
checks: empty attrs parse, id-without-value refused).
LenaOS host: `cargo +nightly-2025-01-15 check -p
kernel --target x86_64-unknown-none -Z
build-std=core,compiler_builtins,alloc` PASS.
Preflight: PASS, 9 clauses, 0 errors, 0 warnings —
contract lint only, not proof.

Source: `kernel/src/common/platform/bluetooth.rs` in
`~/workspace/lenaos-bugfix`, 3355 lines, md5
`bb7219c9f52f9892e327548158466210`, GUID link
`8a698c71-75a9-5ed6-b0dd-796ba7f1141b` mirrored both
sides; identical modulo D1 alloc/core→std,
D2 crate/super/spin→host boundary block, D3 ensures
clauses, D4 Drop derives/`#[unconfined]` state-IO
functions. No clause weakened: the single pre-existing
clause (`fmt_addr` length 17) is unchanged and true;
five were added in attempt 1 (`sig_encode` length
≤ 65539 — not equality, counterexample: a 70000-byte
body truncates to the u16 length field, giving 65539;
`config_req_body` 8, `sdp_search_audio_sink` 24,
`avdtp_set_config_body` 12, `avrcp_passthrough` 8),
plus three host-boundary ensures in attempt 2.

## Round 35 bug fixes (proved pre-fix, fixed both sides)

- **Pairing/connection gates**: Just Works auto-confirm,
  legacy PIN `0000` and IO-capability replies went to
  any requester; incoming ACL was accepted from any
  address; an unsolicited link-key notification minted
  a "paired" device; init enabled inquiry+page scan
  (discoverable) despite the comment. Now pairing
  replies only for a pairing this stack initiated
  (negative replies otherwise), incoming ACL only from
  an already-paired device, unsolicited link keys /
  names / SSP completions create nothing, scan enable
  is page-scan only (0x02), and SSP/scan-enable/BD_ADDR
  failures fail init instead of being ignored.
- **Auth/encryption downgrade**: `connect()` continued
  unpaired on auth failure/timeout and never requested
  encryption (the ConnectionComplete encryption byte
  was ignored). Now auth failure/timeout drops the ACL,
  encryption is requested (0x0413) and an
  EncryptionChange with status 0 + enabled is required.
- **Response matching**: L2CAP/SDP/AVDTP/AVRCP replies
  were accepted regardless of identifier/transaction/
  signal/SCID/ACL handle; L2CAP proceeded "configured"
  after 8 unrelated packets; channels were global, so
  a second device reused the first's. Now channels are
  per-device/per-handle, every reply is matched
  (including SDP tid and AVRCP op/pressed/ctype —
  rejected AVRCP is an error, not a logged success),
  and config requires both directions.
- **Parser injection/aliasing**: `parse_addr` accepted
  1-digit and `+`-signed groups; HCI events, L2CAP
  signalling, SDP and AVRCP ignored trailing bytes past
  the declared length; SDP clamped truncated lengths,
  ignored continuation state, and counted an Audio
  Sink UUID / L2CAP PSM found *anywhere* in the
  document (embed it in a bogus attribute and the
  device was a sink). Now strict canonical addresses,
  exact lengths everywhere, SDP UUIDs/PSMs only inside
  the class/protocol lists with validated element
  types/sizes, continuation = partial = error, remote
  names control-sanitised and capped (log injection),
  Extended Inquiry Result class/clock offsets fixed
  (one reserved byte, not two) and actually drained.
- **Overflow/termination**: `SbcCaps::negotiate`
  panicked in `clamp` for min>max and could emit a
  bitpool above our encoder's 53; `next_cid` and the
  fixture's `next_remote_cid` wrapped into reserved
  CIDs; FakePeer `local_cid` subtraction underflowed
  on unexpected CIDs; SDP element lengths overflowed
  `pos+hlen+vlen` on 32-bit; `sig_encode` wrapped its
  u16 length; command/pump/scan/connect/L2CAP loops
  only timed out on silence, so an event/pending flood
  spun forever; `sin_approx` looped forever on
  inf/huge input (NaN tone phase); device table and
  H4 feed were unbounded (a large H4 feed silently
  dropped whole valid packets when trimming). All
  checked/bounded/capped now; H4 processes in chunks.
- **Stream state**: `suspend()` addressed the local
  INT SEID instead of the sink ACP SEID; `stream_pcm`
  sent after suspend and could send a partial SBC
  frame; media fell back onto the signalling channel
  if the media channel failed; `disconnect()` left
  channels/stream state behind if the event never
  arrived; AVDTP general reject (message type 01) was
  accepted as success and fragmented packets were
  misread as complete messages. All fixed; AVDTP
  signal/SEID ranges and AVRCP op whitelist validated.

## Findings pinned, not fixed (policy limits)

- Just Works auto-confirm and PIN `0000` remain for a
  pairing the user initiated to a speaker (no display/
  keypad path); link keys are RAM-only, so devices
  re-pair after reboot. Incoming reconnects require a
  stored link key from this boot.
- No real-hardware verification: QEMU has no BT dongle
  model; the fake peer is packet-level only. Encryption
  now being mandatory may surface on a real sink that
  refuses it — that is the intended failure, reported.
- AVDTP fragmented responses and SDP continuation
  reassembly are rejected, not reassembled; sinks that
  fragment Discover/GetCaps or paginate SDP will fail
  honestly rather than partially.
- Host boundary block: `hci_command`/`l2cap_frame`
  mirror platform `mod.rs` (separate component) and
  still truncate oversize params/payloads there;
  callers in this component now cap payloads at the
  672-byte MTU. Host SBC `frame_length` now matches
  LenaOS `sbc.rs` (was a boundary approximation).
- Proof risk: most of the component is `#[unconfined]`
  state/IO code; the six ensures clauses are on small
  pure encoders. `device_mut` eviction and the CID
  allocation scan are first attempts in this component.

## Files
- `src/lib.rt` — translation + host boundary block.
- `tests/differential.rs` — 90 checks, strip recipe in
  header (generated `tests/lib.rs` deleted after run).
- `proofs/Lib.antt` — auto tactic.
- `proofs/Invariants.antt` — loop invariants (attempt 2, unchanged in attempt 3).
