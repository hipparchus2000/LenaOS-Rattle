# locale-catalogue

> **Update 21 Dec 2026 (round 25): PROVED.** Bazel proved
> target `//locale-catalogue/proved:locale_catalogue` exit 0
> on the Rattle VM. What it took: plural_category clause
> `result` -> `result.now` (&str is RefValue (List ℕ), unlike
> String), counted scans in Locale/KeyboardLayout `index()`
> replacing iter().position closure (same first-match
> semantics), `#![total(derives)]` for derived eq totality.
> No clause weakened. Differential (stripped Rust,
> overflow-checks on) run_all PASS incl. Jeff boundary +
> seeded-random + type-boundary/midpoint samples; catalogue
> rows byte-identical to LenaOS i18n_table.rs (160/160).
> No real bug found; quirks below preserved as-is.

Slice 1 of LenaOS/Rattle (see `../../docs/PLAN.md`): the LenaOS
locale string catalogue — lookup, English fallback, placeholder
formatting, plural categories, month/weekday names, first
weekday, separators, collation keys, dead-key composition, and
the `Locale` type itself (names, RTL flag, parsing, defaults).

> **Status: UNVERIFIED — compile pending.** Translated as-is
> 19 Dec 2026 by reading the LenaOS source text only (nothing
> executed). Not compiled, not proved, differential vectors not
> run. Compilation and proof wait for a ≥32 GiB x86-64 Linux
> machine (Rattle bootstrap: 4–6 h, 12 cores; running programs
> wants 16 GiB). An unproved build must never be presented as
> verified. Not pushed; parent coordinates.

## Files

| File | Contents |
|---|---|
| `src/locale.rt` | `Locale` + adjacent `KeyboardLayout`, contracts where clear |
| `src/i18n.rt` | Catalogue lookup/fallback and all `i18n.rs` helpers, contracts where clear |
| `src/catalogue_table.rs` | `CATALOGUE` data, copied verbatim (160 keys × 13 columns) |
| `differential_tests.rs` | Differential vectors as assertions; run against Rust original and Rattle build on compile day |

Crate layout (VM-proven 19 Dec 2026): `src/lib.rt` module root
declaring `catalogue_table`, `i18n`, `locale`; sources are
`.rt`. See `../../docs/CONTRACT-FIXES.md`.

## Source provenance

Read from `~/workspace/lenaos-beta101/slice2/` (the newest tree
present; slice1/accessibility trees carry the older 84-key
catalogue, slice2 the current 160-key one). SHA-256 of sources
as read:

- `kernel/src/common/platform/i18n.rs` (279 lines) —
  `df06f61d37333a24994c9743fea89692fab34b294c860884e721a81dbcb030f1`
- `kernel/src/common/platform/i18n_table.rs` (165 lines) —
  `fdbbcc71cfca832913d32dd59b418ac1c8296a62118eb596c33fa11b4f48f130`
- `kernel/src/common/platform/mod.rs` (Locale at lines 74–176,
  KeyboardLayout 178–208) —
  `3e9a8883b27de495700f75a384c400052e495ebbd72f39f53904d10d8ba9c2a0`
- `system/i18n/catalogue.txt` (166 lines, 160 keys × 14 fields
  incl. key; columns en es de fr pt it nl pl ru zh ja ar he) —
  `92bc93ece08c94520b6ef164b0e84a66cd61cb5696cc7dac7d213829e1d817c1`

Existing LenaOS checks mirrored in the vectors:
`tests/i18n_catalogue_host.py` (catalogue completeness) and the
locale self-test block in `platform/mod.rs` (~lines 1291–1370).
Translations in the catalogue are machine-drafted, ar/he
included — carried over as-is, never presented as native.

## Translation deltas (only these)

- `alloc::` → `std::` paths (`String`, `Vec`, `format!`,
  `cmp::Ordering`): Rattle targets Linux userspace, not the
  bare-metal kernel.
- Module paths `super::…` → `crate::…` per the layout above.
- `#[total]` / `ensures { … }` contracts and QUIRK notes added.
  Contract syntax follows the Rattle guide examples
  (`ensures { result ≡ … }`, `⊎` = or, `#[total]` = never
  panics + terminates); the exact AnTT vocabulary for
  string/enum equality must be confirmed against the toolchain.
- Logic, tables and string data otherwise unchanged. Nothing
  was fixed or improved; quirks are preserved and flagged.

## Contracts stated

- `column(loc) < 13` — makes `cols[column(loc)]` in bounds.
- `Locale::index() < 14`, `KeyboardLayout::index() < 5`.
- `plural_category` returns one of the six category strings.
- `first_weekday ∈ {0, 5, 6}`.
- `#[total]` on every non-allocating function (lookup, names,
  plurals, separators, dead keys, locale identity). Allocating
  functions (`format_message`, `collation_key`, `compare`,
  `from_name`) deliberately carry no totality claim.

## Contracts still to state in AnTT specs (compile day)

- Slice-1 headline, conditional on the catalogue data
  invariant (keys unique, every English cell non-empty — true
  of shipped data, where every cell is filled): every shipped
  key resolves in every locale or falls back to en-GB, result
  never blank, missing key → `"<missing message>"`, no panic.
  The function alone does not guarantee non-blank (empty
  English cell ⇒ blank result), so this is not claimed as an
  unconditional `ensures`.
- RTL flag correctness: `is_rtl` true exactly for ar-EG/he-IL.
- Round-trips: `from_index(index()) ≡ self`,
  `from_name(name()) ≡ Some(self)` for all 14 locales.
- `separators`: decimal ≠ thousands in every locale.

## Findings / quirks preserved as-is

(For reporting back as LenaOS issues, per plan — not fixed here.)

1. `message_in`: first matching key wins; exact match only;
   empty locale cell → English cell; empty English cell →
   blank result despite the "never silently blank" doc.
   Currently unreachable: all 160×13 cells are filled, so the
   fallback is dead code for shipped data.
2. `format_message`: sequential substitution — an argument
   containing a later placeholder (`{1}`) is itself
   substituted. No shipped catalogue string contains a `{n}`
   placeholder, so this is untestable through the public API
   with shipped data; vectors pin only no-placeholder behaviour.
3. `Locale::from_name`: region ignored except en-GB/en-US
   (`en-au` → en-GB, `fr-CA` → fr-FR) but `us-en` → None;
   `iw` → he-IL; empty/leading-dash → None.
4. `month_name` clamps (0 → January, ≥13 → December) while
   `weekday_name` wraps modulo 7 — inconsistent, both kept.
5. Plurals: pl/ru never return `zero`/`other` (0 → `many`);
   fr/pt 0 → `one`; ar few/many decided on `n % 100`
   (102 → `other`, 103 → `few`); he round tens >10 → `many`.
6. `compare` ignores its locale argument entirely.
7. `collation_key` folds only listed precomposed chars;
   combining marks pass through unfolded.
8. `compose_dead` covers only listed pairs (`~u`, `^c`, `,s`
   → None).

## Differential vectors

`differential_tests.rs`: catalogue shape (160 keys, unique,
all cells filled) + exhaustive every-key × every-locale
resolution, lookup/fallback/marker, formatting, locale
identity/parsing/RTL, plural boundaries for ar/he/pl/ru/fr/pt/
zh/ja, month clamp vs weekday wrap, separators, collation
folding, dead keys. Expected values derived by reading source,
not executing it. On compile day run the same file against the
extracted Rust original and the Rattle build; both must pass
identically, and any mismatch is investigated, not edited away.
