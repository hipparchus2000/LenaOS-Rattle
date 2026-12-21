//! Differential test vectors for the locale-catalogue
//! translation, as plain Rust-dialect assertions.
//!
//! UNVERIFIED / NOT RUN: expected values were derived by
//! reading the LenaOS source (see README.md provenance),
//! not by executing it. On the >=32 GiB compile machine,
//! run this same file against (a) the Rust original
//! extracted unchanged and (b) the Rattle build; both must
//! pass identically. Any mismatch is a translation bug or
//! a wrong vector — investigate, do not just edit the
//! vector to match.
//!
//! Assumed crate layout: `crate::locale::Locale`,
//! `crate::i18n::*`, `crate::catalogue_table::CATALOGUE`.
//! Adjust paths at compile time; assertions must not change.

use std::cmp::Ordering;

use crate::catalogue_table::CATALOGUE;
use crate::i18n::{
    collation_key, column, compare, compose_dead, first_weekday,
    format_message, message_in, month_name, plural_category,
    separators, weekday_name,
};
use crate::locale::{KeyboardLayout, Locale};

pub fn run_all() {
    catalogue_shape();
    message_lookup();
    format_substitution();
    locale_identity();
    plurals();
    calendar_names();
    separators_and_first_weekday();
    collation();
    dead_keys();
    jeff_method();
}

fn catalogue_shape() {
    // Shipped catalogue: 160 keys x 13 columns, every cell
    // filled, keys unique (host test in LenaOS asserts the
    // same of catalogue.txt).
    assert_eq!(CATALOGUE.len(), 160);
    for (i, (key, cols)) in CATALOGUE.iter().enumerate() {
        assert!(!key.is_empty());
        for cell in cols {
            assert!(!cell.is_empty(), "empty cell: {key}");
        }
        for (other, _) in &CATALOGUE[i + 1..] {
            assert_ne!(key, other, "duplicate key");
        }
    }
    // Slice-1 contract, exhaustive form: every shipped key
    // resolves non-empty in every locale, never the marker.
    for loc in Locale::ALL {
        for (key, _) in CATALOGUE {
            let s = message_in(loc, key);
            assert!(!s.is_empty());
            assert_ne!(s, "<missing message>");
        }
    }
}

fn message_lookup() {
    assert_eq!(message_in(Locale::EnGb, "settings"), "Settings");
    // en-US shares the English column.
    assert_eq!(message_in(Locale::EnUs, "settings"), "Settings");
    assert_eq!(message_in(Locale::EsEs, "settings"), "Ajustes");
    assert_eq!(message_in(Locale::DeDe, "settings"), "Einstellungen");
    assert_eq!(message_in(Locale::DeDe, "files"), "Dateien");
    assert_eq!(
        message_in(Locale::DeDe, "choose_language"),
        "Wähle deine Sprache"
    );
    assert_eq!(message_in(Locale::ZhCn, "settings"), "设置");
    assert_eq!(message_in(Locale::JaJp, "settings"), "設定");
    assert_eq!(message_in(Locale::ArEg, "settings"), "الإعدادات");
    assert_eq!(message_in(Locale::HeIl, "settings"), "הגדרות");
    assert_eq!(message_in(Locale::ArEg, "welcome"), "مرحباً");
    // Missing keys: visible marker, never blank, never panic.
    assert_eq!(message_in(Locale::EnGb, "no_such_key"), "<missing message>");
    assert_eq!(message_in(Locale::ArEg, "no_such_key"), "<missing message>");
    assert_eq!(message_in(Locale::EnGb, ""), "<missing message>");
    // Exact match only: case/whitespace variants miss.
    assert_eq!(message_in(Locale::EnGb, "Settings"), "<missing message>");
    assert_eq!(message_in(Locale::EnGb, " settings"), "<missing message>");
    assert_eq!(message_in(Locale::EnGb, "settings "), "<missing message>");
}

fn format_substitution() {
    // NOTE: no shipped catalogue string contains a {n}
    // placeholder (checked by reading catalogue.txt), so
    // placeholder substitution cannot be exercised through
    // the public API with shipped data. The sequential-
    // substitution quirk documented in src/i18n.rt needs a
    // synthetic template to test; until then these vectors
    // pin only the no-placeholder behaviour.
    assert_eq!(format_message(Locale::EnGb, "welcome", &[]), "Welcome");
    assert_eq!(format_message(Locale::EnGb, "welcome", &["x"]), "Welcome");
    assert_eq!(
        format_message(Locale::DeDe, "welcome", &["x", "y"]),
        "Willkommen"
    );
    assert_eq!(
        format_message(Locale::EnGb, "no_such_key", &["x"]),
        "<missing message>"
    );
}

fn locale_identity() {
    assert_eq!(Locale::ALL.len(), 14);
    for loc in Locale::ALL {
        assert_eq!(Locale::from_index(loc.index()), loc);
        assert_eq!(Locale::from_name(loc.name()), Some(loc));
        assert!(loc.default_timezone().contains('/'));
        assert!(column(loc) < 13);
    }
    assert_eq!(Locale::EnGb.index(), 0);
    assert_eq!(Locale::HeIl.index(), 13);
    assert_eq!(Locale::from_index(14), Locale::EnGb);
    assert_eq!(Locale::from_index(u32::MAX), Locale::EnGb);
    assert_eq!(Locale::EnGb.next(), Locale::EnUs);
    assert_eq!(Locale::HeIl.next(), Locale::EnGb);
    assert_eq!(column(Locale::EnGb), 0);
    assert_eq!(column(Locale::EnUs), 0);
    assert_eq!(column(Locale::EsEs), 1);
    assert_eq!(column(Locale::ArEg), 11);
    assert_eq!(column(Locale::HeIl), 12);
    // RTL flag: exactly Arabic and Hebrew.
    for loc in Locale::ALL {
        assert_eq!(loc.is_rtl(), matches!(loc, Locale::ArEg | Locale::HeIl));
    }
    assert_eq!(Locale::DeDe.name(), "de-DE");
    assert_eq!(Locale::DeDe.native_name(), "Deutsch");
    assert_eq!(Locale::DeDe.default_timezone(), "Europe/Berlin");
    assert_eq!(Locale::DeDe.default_keyboard_layout(), KeyboardLayout::De);
    assert_eq!(Locale::EnGb.default_keyboard_layout(), KeyboardLayout::Uk);
    assert_eq!(Locale::EnUs.default_keyboard_layout(), KeyboardLayout::Us);
    assert_eq!(Locale::JaJp.default_keyboard_layout(), KeyboardLayout::Us);
    // from_name semantics, quirks included.
    assert_eq!(Locale::from_name("en-GB"), Some(Locale::EnGb));
    assert_eq!(Locale::from_name("EN-us"), Some(Locale::EnUs));
    assert_eq!(Locale::from_name("gb"), Some(Locale::EnGb));
    assert_eq!(Locale::from_name("us"), Some(Locale::EnUs));
    assert_eq!(Locale::from_name("en-au"), Some(Locale::EnGb));
    assert_eq!(Locale::from_name("fr-CA"), Some(Locale::FrFr));
    assert_eq!(Locale::from_name("pt_BR"), Some(Locale::PtPt));
    assert_eq!(Locale::from_name("iw"), Some(Locale::HeIl));
    assert_eq!(Locale::from_name("he-IL"), Some(Locale::HeIl));
    assert_eq!(Locale::from_name(""), None);
    assert_eq!(Locale::from_name("us-en"), None);
    assert_eq!(Locale::from_name("-gb"), None);
    assert_eq!(Locale::from_name("cy"), None);
    assert_eq!(Locale::from_name("deutsch"), None);
    // KeyboardLayout adjacency.
    assert_eq!(KeyboardLayout::from_index(5), KeyboardLayout::Uk);
    assert_eq!(KeyboardLayout::Fr.next(), KeyboardLayout::Uk);
    assert_eq!(KeyboardLayout::from_name("uk"), Some(KeyboardLayout::Uk));
    assert_eq!(KeyboardLayout::from_name(" uk"), None);
}

fn plurals() {
    // Default rule (en/de/it/nl/…): one iff n == 1.
    assert_eq!(plural_category(Locale::EnGb, 0), "other");
    assert_eq!(plural_category(Locale::EnGb, 1), "one");
    assert_eq!(plural_category(Locale::EnGb, 2), "other");
    // fr/pt: 0 counts as one.
    assert_eq!(plural_category(Locale::FrFr, 0), "one");
    assert_eq!(plural_category(Locale::PtPt, 0), "one");
    assert_eq!(plural_category(Locale::FrFr, 2), "other");
    // zh/ja: always other.
    for n in [0, 1, 2, 100] {
        assert_eq!(plural_category(Locale::ZhCn, n), "other");
        assert_eq!(plural_category(Locale::JaJp, n), "other");
    }
    // Arabic: all six, few/many decided on n % 100.
    assert_eq!(plural_category(Locale::ArEg, 0), "zero");
    assert_eq!(plural_category(Locale::ArEg, 1), "one");
    assert_eq!(plural_category(Locale::ArEg, 2), "two");
    assert_eq!(plural_category(Locale::ArEg, 3), "few");
    assert_eq!(plural_category(Locale::ArEg, 10), "few");
    assert_eq!(plural_category(Locale::ArEg, 11), "many");
    assert_eq!(plural_category(Locale::ArEg, 99), "many");
    assert_eq!(plural_category(Locale::ArEg, 100), "other");
    assert_eq!(plural_category(Locale::ArEg, 102), "other");
    assert_eq!(plural_category(Locale::ArEg, 103), "few");
    assert_eq!(plural_category(Locale::ArEg, 111), "many");
    // Hebrew: one/two/many(round tens > 10)/other.
    assert_eq!(plural_category(Locale::HeIl, 0), "other");
    assert_eq!(plural_category(Locale::HeIl, 1), "one");
    assert_eq!(plural_category(Locale::HeIl, 2), "two");
    assert_eq!(plural_category(Locale::HeIl, 3), "other");
    assert_eq!(plural_category(Locale::HeIl, 10), "other");
    assert_eq!(plural_category(Locale::HeIl, 11), "other");
    assert_eq!(plural_category(Locale::HeIl, 20), "many");
    assert_eq!(plural_category(Locale::HeIl, 100), "many");
    // Polish/Russian: one/few/many, never zero/other.
    for loc in [Locale::PlPl, Locale::RuRu] {
        assert_eq!(plural_category(loc, 0), "many");
        assert_eq!(plural_category(loc, 1), "one");
        assert_eq!(plural_category(loc, 2), "few");
        assert_eq!(plural_category(loc, 4), "few");
        assert_eq!(plural_category(loc, 5), "many");
        assert_eq!(plural_category(loc, 11), "many");
        assert_eq!(plural_category(loc, 12), "many");
        assert_eq!(plural_category(loc, 14), "many");
        assert_eq!(plural_category(loc, 21), "one");
        assert_eq!(plural_category(loc, 22), "few");
        assert_eq!(plural_category(loc, 25), "many");
        assert_eq!(plural_category(loc, 101), "one");
        assert_eq!(plural_category(loc, 111), "many");
        assert_eq!(plural_category(loc, 112), "many");
        assert_eq!(plural_category(loc, 122), "few");
    }
}

fn calendar_names() {
    assert_eq!(month_name(Locale::EnGb, 1), "January");
    assert_eq!(month_name(Locale::EnGb, 12), "December");
    // Clamping, not wrapping.
    assert_eq!(month_name(Locale::EnGb, 0), "January");
    assert_eq!(month_name(Locale::EnGb, 13), "December");
    assert_eq!(month_name(Locale::EnGb, u32::MAX), "December");
    assert_eq!(month_name(Locale::DeDe, 3), "März");
    assert_eq!(month_name(Locale::JaJp, 12), "12月");
    assert_eq!(month_name(Locale::ArEg, 1), "يناير");
    assert_eq!(month_name(Locale::EnUs, 6), "June");
    assert_eq!(weekday_name(Locale::EnGb, 0), "Monday");
    assert_eq!(weekday_name(Locale::EnGb, 6), "Sunday");
    // Wrapping modulo 7, not clamping.
    assert_eq!(weekday_name(Locale::EnGb, 7), "Monday");
    assert_eq!(weekday_name(Locale::EnGb, 13), "Sunday");
    assert_eq!(weekday_name(Locale::EsEs, 0), "lunes");
    assert_eq!(weekday_name(Locale::EnUs, 0), "Monday");
}

fn separators_and_first_weekday() {
    assert_eq!(separators(Locale::EnGb), ('.', ','));
    assert_eq!(separators(Locale::HeIl), ('.', ','));
    assert_eq!(separators(Locale::DeDe), (',', '.'));
    assert_eq!(separators(Locale::EsEs), (',', '.'));
    assert_eq!(separators(Locale::FrFr), (',', ' '));
    assert_eq!(separators(Locale::PlPl), (',', ' '));
    assert_eq!(separators(Locale::RuRu), (',', ' '));
    assert_eq!(separators(Locale::ArEg), ('\u{66b}', '\u{66c}'));
    for loc in Locale::ALL {
        let (dec, thou) = separators(loc);
        assert_ne!(dec, thou);
    }
    assert_eq!(first_weekday(Locale::EnGb), 0);
    assert_eq!(first_weekday(Locale::DeDe), 0);
    assert_eq!(first_weekday(Locale::ArEg), 5);
    assert_eq!(first_weekday(Locale::EnUs), 6);
    assert_eq!(first_weekday(Locale::HeIl), 6);
}

fn collation() {
    let key = |s: &str| collation_key(s).into_iter().collect::<String>();
    assert_eq!(key("Äpfel"), "apfel");
    assert_eq!(key("Straße"), "strasse");
    assert_eq!(key("Æsop"), "aesop");
    assert_eq!(key("Œuvre"), "oeuvre");
    assert_eq!(key("Łódź"), "lodz");
    assert_eq!(key("İstanbul"), "istanbul");
    assert_eq!(key("Ñoño"), "nono");
    assert_eq!(key("Москва"), "москва");
    assert_eq!(key(""), "");
    assert_eq!(compare(Locale::DeDe, "Äpfel", "Banane"), Ordering::Less);
    assert_eq!(compare(Locale::EnGb, "cafe", "café"), Ordering::Equal);
    // Locale argument currently ignored.
    assert_eq!(compare(Locale::EsEs, "ñ", "n"), Ordering::Equal);
    assert_eq!(compare(Locale::EnGb, "b", "a"), Ordering::Greater);
}

fn dead_keys() {
    assert_eq!(compose_dead('\'', 'e'), Some('é'));
    assert_eq!(compose_dead('~', 'n'), Some('ñ'));
    assert_eq!(compose_dead(',', 'c'), Some('ç'));
    assert_eq!(compose_dead('^', 'w'), Some('ŵ'));
    assert_eq!(compose_dead('"', 'U'), Some('Ü'));
    assert_eq!(compose_dead('`', 'a'), Some('à'));
    assert_eq!(compose_dead('~', 'u'), None);
    assert_eq!(compose_dead('^', 'c'), None);
    assert_eq!(compose_dead('x', 'a'), None);
    assert_eq!(compose_dead('\'', '1'), None);
}

/// Jeff standing testing method (21 Dec 2026): boundary
/// limit-1/limit/limit+1, ~3 seeded-random values across the
/// good range, 2 above, 2 below (fixed LCG seed, reproducible),
/// plus storage-type boundaries and midpoints between type
/// boundary and nearest valid end.
fn jeff_method() {
    // Deterministic LCG (Numerical Recipes constants).
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut rnd = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as u32
    };
    // Locale::from_index, valid 0..=13 (u32): boundaries
    // 0/13/14, type max + midpoint (~2^31), seeded good/above.
    assert_eq!(Locale::from_index(0), Locale::EnGb);
    assert_eq!(Locale::from_index(13), Locale::HeIl);
    assert_eq!(Locale::from_index(14), Locale::EnGb);
    assert_eq!(Locale::from_index(15), Locale::EnGb);
    assert_eq!(Locale::from_index(u32::MAX), Locale::EnGb);
    assert_eq!(Locale::from_index(u32::MAX / 2), Locale::EnGb);
    for _ in 0..3 {
        let i = rnd() % 14;
        assert_eq!(Locale::from_index(i).index(), i);
    }
    for _ in 0..2 {
        assert_eq!(Locale::from_index(14 + rnd() % 1000), Locale::EnGb);
    }
    // KeyboardLayout::from_index, valid 0..=4.
    assert_eq!(KeyboardLayout::from_index(4), KeyboardLayout::Fr);
    assert_eq!(KeyboardLayout::from_index(5), KeyboardLayout::Uk);
    assert_eq!(KeyboardLayout::from_index(u32::MAX), KeyboardLayout::Uk);
    assert_eq!(KeyboardLayout::from_index(u32::MAX / 2), KeyboardLayout::Uk);
    for _ in 0..3 {
        let i = rnd() % 5;
        assert_eq!(KeyboardLayout::from_index(i).index(), i);
    }
    // month_name, valid 1..=12 (u32), clamps outside.
    const EN_MONTHS: [&str; 12] = ["January","February","March","April","May","June",
        "July","August","September","October","November","December"];
    for m in [0u32, 1, 2, 11, 12, 13, 14, u32::MAX / 2, u32::MAX] {
        assert_eq!(month_name(Locale::EnGb, m), EN_MONTHS[(m.clamp(1, 12) - 1) as usize]);
    }
    for _ in 0..3 {
        let m = 1 + rnd() % 12;
        assert_eq!(month_name(Locale::EnGb, m), EN_MONTHS[(m - 1) as usize]);
    }
    for _ in 0..2 {
        assert_eq!(month_name(Locale::EnGb, 13 + rnd() % 10000), "December");
    }
    // weekday_name, valid 0..=6 (u32), wraps modulo 7.
    const EN_DAYS: [&str; 7] = ["Monday","Tuesday","Wednesday","Thursday","Friday","Saturday","Sunday"];
    for d in [0u32, 1, 5, 6, 7, 8, 13, 14, u32::MAX / 2, u32::MAX] {
        assert_eq!(weekday_name(Locale::EnGb, d), EN_DAYS[(d % 7) as usize]);
    }
    for _ in 0..3 {
        let d = rnd() % 7;
        assert_eq!(weekday_name(Locale::EnGb, d), EN_DAYS[d as usize]);
    }
    for _ in 0..2 {
        let d = 7 + rnd() % 10000;
        assert_eq!(weekday_name(Locale::EnGb, d), EN_DAYS[(d % 7) as usize]);
    }
    // plural_category (u64): threshold boundaries, type max
    // and midpoint, seeded samples; property form per locale.
    let cats = ["zero", "one", "two", "few", "many", "other"];
    let mut ns: Vec<u64> = vec![0, 1, 2, 3, 4, 5, 10, 11, 12, 14, 20, 21, 22, 25,
        99, 100, 101, 102, 103, 110, 111, 112, 122, u64::MAX / 2, u64::MAX];
    for _ in 0..3 { ns.push((rnd() % 1000) as u64); }
    for _ in 0..2 { ns.push(1000 + (rnd() % 100000) as u64); }
    for loc in Locale::ALL {
        for &n in &ns {
            let c = plural_category(loc, n);
            assert!(cats.contains(&c), "{loc:?} {n} -> {c}");
            match loc {
                Locale::ZhCn | Locale::JaJp => assert_eq!(c, "other"),
                Locale::FrFr | Locale::PtPt => assert_eq!(c == "one", n <= 1),
                Locale::PlPl | Locale::RuRu => assert!(c != "zero" && c != "other"),
                Locale::HeIl => assert_eq!(c == "many", n > 10 && n % 10 == 0),
                Locale::ArEg => {
                    if n == 0 { assert_eq!(c, "zero"); }
                    if n == 1 { assert_eq!(c, "one"); }
                    if n == 2 { assert_eq!(c, "two"); }
                }
                _ => assert_eq!(c == "one", n == 1),
            }
        }
    }
    // column / first_weekday / separators over every locale,
    // plus index/next round-trips (wrap boundary included).
    for loc in Locale::ALL {
        assert!(column(loc) < 13);
        assert!(matches!(first_weekday(loc), 0 | 5 | 6));
        let (dec, thou) = separators(loc);
        assert_ne!(dec, thou);
        assert_eq!(Locale::from_index(loc.index()), loc);
        assert_eq!(loc.next().index(), (loc.index() + 1) % 14);
        assert!(!message_in(loc, "welcome").is_empty());
    }
    // compose_dead seeded char pairs: Some only for listed
    // accents; collation of seeded catalogue keys non-empty
    // and lowercase-folded (no ASCII uppercase survives).
    let accents = ['\'', '`', '^', '"', '~', ',', 'x', '1'];
    for _ in 0..16 {
        let a = accents[(rnd() % 8) as usize];
        let b = (b'a' + (rnd() % 26) as u8) as char;
        if compose_dead(a, b).is_some() {
            assert!(accents[..6].contains(&a));
        }
    }
    for _ in 0..8 {
        let (key, _) = CATALOGUE[(rnd() as usize) % CATALOGUE.len()];
        let folded = collation_key(key);
        assert!(!folded.is_empty());
        assert!(folded.iter().all(|c| !c.is_ascii_uppercase()));
    }
}
