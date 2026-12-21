# platform — platform core: clipboard, locale/layout, settings, display, ACPI power, IPP printing, HCI/L2CAP packets, S3

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **82/82 passed 21 Dec 2026** (round 10).
Preflight (`tools/preflight/preflight.py platform`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/mod.rs`, 1884 lines, md5
`7f73f6e6d596d3671cb619328e611605`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 2179 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
Unsafe in source (ACPI/ports/MSR/S3 asm) kept verbatim behind cfg gates; differential tests never call shutdown/suspend/init_acpi(nonzero)/thermal_report on the host. Submodule declarations are boundary placeholder modules; sibling references route to host::.

## Findings pinned, not fixed

- load_settings only ever turns contrast/reader/mic/wake on (matching 'on'); an explicit 'off' in the file does not clear a previously-set true, and reader_voice only sets Piper, never back to formant. Unknown keys go to accessibility::load_setting, including misspelled known keys.
- save_settings rewrites the whole file from in-memory state plus accessibility lines; any other keys previously in /settings.cfg are dropped. Setters before load_settings() silently do not persist (SETTINGS_LOADED gate).
- apply_locale_with_defaults saves twice (locale, then layout) so a crash between leaves a mismatched pair; format_date/money do no range validation (month 13, day 0 format happily); JaJp money formats minor units as whole yen via format_int(minor) including sign handling separate from sign prefix (negative yen double-signs: sign + format_int(negative)).
- layout_char dead-key state is a single global: a dead key pressed, then layout switched or another app focused, still composes into the next character; DE/ES/FR tables are partial (shifted digit rows mostly fall through to the US base char).
- init_acpi trusts RSDP/XSDT/FADT/DSDT lengths and addresses from firmware without checksum verification; scan_sleep_package matches the first byte pattern anywhere in AML, including inside strings/other packages, and returns None on a WordPrefix/DWordPrefix SLP_TYP instead of continuing the scan.
- acpi_shutdown does not check pm1a_cnt <= 0xFFFF before truncating to u16 port (acpi_suspend does); thermal_report reads TjMax MSR unconditionally once DTS is present.
- IPP: print_document marks the job 'sent' on any parseable IPP response including error status codes; response early-stop parses headers+64 bytes and can stop on a truncated-but-parseable prefix; spool evicts the oldest job silently at 8. ipp_attr truncates name/value lengths to u16 without checking.
- hci_command silently truncates params to 255 bytes; l2cap_frame length fields wrap for payloads over 65531 bytes; clipboard is a single owner-less slot readable by any caller in the address space (documented design).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 82 checks, strip recipe in header.

Round 8 (21 Dec 2026): volatile/MMIO helpers removed;
phys_read and acpi_suspend are validate-then-refuse host stubs
(kernel counterpart keeps phys reads + S3 trampoline). Proved
build reaches tactic goals only (14 functions).

Round 9 (21 Dec 2026): tactic-goal bounds fixed in code —
clipboard_len min(65536), Locale/KeyboardLayout next()
modulo before +1, format_int separator without subtraction,
u32_at/u64_at/scan_sleep_package checked offsets, ipp_attr
and l2cap_frame truncate to u16 length fields instead of
wrapping (supersedes the ipp_attr/l2cap findings above).
Result: tactic-goal functions 14 -> 5 (init_acpi,
print_document, selftest, timer elapsed_ms, net poll).

Round 10 (21 Dec 2026, local only, proved build NOT rerun):
the 5 remaining tactic-goal functions fixed in code, no
contract weakened (the one ensures clause is untouched).
init_acpi: phys_read return lengths validated before
indexing (rsdp/header/table/hdr/fadt), FADT byte guards on
fadt.len() not the requested fadt_len, FACS signature via
get(0..4), entries divisor max(1) and count min(16375) —
both no-ops given entry_size 4/8 and the 64 KiB table cap,
bounding 36 + e * entry_size. print_document: deadline
saturating_add(5000), recv count clamped to buf.len()
before slicing, header/body split via get(split+4..)
instead of indexing on a windows-position bound, and the
wait loop given an explicit 1e9 iteration bound (5 s
deadline stays primary; bound only bites on a stuck
timer) so it has a termination variant. selftest:
pass/fail counters saturating (submodule counts are
arbitrary u32), glyph-ink sum saturating fold, clipboard
fixture via repeat() instead of from_utf8().unwrap(), IPP
shape check via first()/get() instead of indexing.
timer elapsed_ms and net poll: saturating_add instead of
+= (wrapping timer would resurrect deadlines).
Differential 82/82 and preflight clean after the edits;
strip recipe in tests/differential.rs updated for
targets/unconfined/Drop/host-lock. Remaining: rerun the
proved build on the VM to confirm tactic goals 5 -> 0;
until then this is unverified, and any goal the auto
tactic still leaves will name the exact op.
