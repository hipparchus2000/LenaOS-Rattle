// Differential vectors for folder-model. UNVERIFIED as
// Rattle (round 28 proved-build prep, local only).
//   { grep -v -E '^#!\[targets|^\s*ensures \{' src/lib.rt \
//       | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g';
//     cat tests/differential.rs; } > /tmp/fm-diff.rs
//   ~/.cargo/bin/rustc -O -C overflow-checks=on \
//     --edition 2021 /tmp/fm-diff.rs -o /tmp/fm-diff
// Mirrors the LenaOS unit tests in
// kernel/src/common/process/folder_model.rs. Round 28:
// creation-gate/immutability/menu/dispatch regressions,
// Jeff boundary limit-1/limit/limit+1, seeded-random
// crash roundtrips, storage-type extremes + halfway.
fn main() {
    let mut checks = 0;
    // Launch vs Resources.
    assert_eq!(icon_action(ResourceKind::InstalledApp, Click::Primary), IconAction::Launch); checks += 1;
    assert_eq!(icon_action(ResourceKind::InstalledApp, Click::Context), IconAction::OpenResources); checks += 1;
    assert_eq!(icon_action(ResourceKind::SystemWebApp, Click::Primary), IconAction::Launch); checks += 1;
    assert_eq!(icon_action(ResourceKind::SystemWebApp, Click::Context), IconAction::OpenResources); checks += 1;
    assert_eq!(icon_action(ResourceKind::Bookmark, Click::Primary), IconAction::OpenBookmark); checks += 1;
    assert_eq!(icon_action(ResourceKind::Bookmark, Click::Context), IconAction::OpenResources); checks += 1;
    for k in [ResourceKind::Document, ResourceKind::Trash, ResourceKind::Backup,
              ResourceKind::AppData, ResourceKind::UserAccount, ResourceKind::AbSlot,
              ResourceKind::CrashDump, ResourceKind::Model, ResourceKind::Device,
              ResourceKind::Share, ResourceKind::GameSave, ResourceKind::Album,
              ResourceKind::Project, ResourceKind::Folder] {
        assert_eq!(icon_action(k, Click::Primary), IconAction::OpenFolder);
        assert_eq!(icon_action(k, Click::Context), IconAction::OpenFolder);
    }
    checks += 1;
    assert!(APP_RESOURCES.contains(&ResourceKind::CrashDump)); checks += 1;
    assert!(USER_RESOURCES.contains(&ResourceKind::Trash)); checks += 1;
    assert!(USER_RESOURCES.contains(&ResourceKind::Model)); checks += 1;

    // Read-only enforcement.
    for k in [ResourceKind::SystemWebApp, ResourceKind::AbSlot, ResourceKind::Backup] {
        assert!(k.read_only_to_user());
        assert_eq!(check_write(k, Actor::User, false), Err(FolderError::ReadOnly));
        assert_eq!(check_write(k, Actor::SignedUpdate, false), Ok(()));
    }
    checks += 1;
    assert_eq!(check_write(ResourceKind::CrashDump, Actor::Supervisor, true), Ok(())); checks += 1;
    assert_eq!(check_write(ResourceKind::CrashDump, Actor::Supervisor, false), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(check_write(ResourceKind::CrashDump, Actor::User, true), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(check_write(ResourceKind::Device, Actor::SignedUpdate, true), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(check_write(ResourceKind::AppData, Actor::OwningApp, false), Ok(())); checks += 1;
    assert_eq!(check_write(ResourceKind::GameSave, Actor::OtherApp, false), Err(FolderError::ReadOnly)); checks += 1;

    // Names and table.
    assert!(valid_entry_name("My App")); checks += 1;
    assert!(!valid_entry_name("a/b")); checks += 1;
    assert!(!valid_entry_name("Resources")); checks += 1;
    assert!(!valid_entry_name("..")); checks += 1;
    let mut t = FolderTable::new();
    let app = t.add(0, ResourceKind::InstalledApp, "Notes", Actor::User).unwrap(); checks += 1;
    assert_eq!(t.add(0, ResourceKind::Folder, "Notes", Actor::User), Err(FolderError::Duplicate)); checks += 1;
    let settings = t.add(0, ResourceKind::SystemWebApp, "Settings", Actor::SignedUpdate).unwrap(); checks += 1;
    assert_eq!(t.add(settings, ResourceKind::Folder, "hack", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    let trash = t.add(0, ResourceKind::Trash, "Bin", Actor::User).unwrap(); checks += 1;
    assert_eq!(t.add(trash, ResourceKind::Bookmark, "site", Actor::User), Err(FolderError::Forbidden)); checks += 1;
    assert_eq!(t.rename(settings, "Pwned", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(t.remove(settings, Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    let dump = t.add(app, ResourceKind::CrashDump, "crash-1-g1-t5-panic", Actor::Supervisor).unwrap(); checks += 1;
    assert_eq!(t.rename(dump, "renamed", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(t.remove(dump, Actor::User), Ok(())); checks += 1;
    assert!(t.count() <= 64); checks += 1;

    // Crash-dump naming and GUID link.
    let mut buf = [0u8; 64];
    let n = crash_dump_name(7, 3, 12345, crash_cause::PANIC, &mut buf).unwrap();
    assert_eq!(&buf[..n], b"crash-7-g3-t12345-panic"); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-7-g3-t12345-panic"), Some((7, 3, 12345, crash_cause::PANIC))); checks += 1;
    assert_eq!(crash_dump_name(7, 3, 1, crash_cause::CLEAN_EXIT, &mut buf), None); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-07-g3-t1-panic"), None); checks += 1;
    let g = "4f1bacd2-7512-51ed-b4a5-00bbadb07275";
    assert!(valid_guid(g) && dump_links_to_app(g, g)); checks += 1;
    assert!(!dump_links_to_app(g, "542ee481-9099-59c5-a5d3-7f77efb7e9e0")); checks += 1;

    // System webapps: manifest + broker intents.
    let settings_m = settings_manifest();
    let paint_m = paint_manifest();
    assert_eq!(validate_manifest(&settings_m), Ok(())); checks += 1;
    assert_eq!(validate_manifest(&paint_m), Ok(())); checks += 1;
    let mut bad = settings_m; bad.signed = false;
    assert_eq!(validate_manifest(&bad), Err(ManifestError::Unsigned)); checks += 1;
    bad = settings_m; bad.caps |= syscap::RAW_FS;
    assert_eq!(validate_manifest(&bad), Err(ManifestError::ForbiddenCap)); checks += 1;
    bad = settings_m; bad.caps |= syscap::SHELL;
    assert_eq!(validate_manifest(&bad), Err(ManifestError::ForbiddenCap)); checks += 1;
    bad = settings_m; bad.read_only = false;
    assert_eq!(validate_manifest(&bad), Err(ManifestError::NotReadOnly)); checks += 1;
    assert_eq!(decide_intent(&settings_m, SystemIntent::SettingsGet, false), IntentDecision::Allow); checks += 1;
    assert_eq!(decide_intent(&settings_m, SystemIntent::SettingsSet, false), IntentDecision::DenyNeedsConfirm); checks += 1;
    assert_eq!(decide_intent(&settings_m, SystemIntent::SettingsSet, true), IntentDecision::Allow); checks += 1;
    assert_eq!(decide_intent(&paint_m, SystemIntent::SaveFile, false), IntentDecision::DenyNeedsConfirm); checks += 1;
    assert_eq!(decide_intent(&settings_m, SystemIntent::RawFileAccess, true), IntentDecision::DenyForbidden); checks += 1;
    assert_eq!(decide_intent(&paint_m, SystemIntent::ShellExec, true), IntentDecision::DenyForbidden); checks += 1;

    // Bookmarks.
    assert_eq!(validate_bookmark("Example", "https://example.com/page", BookmarkPlacement::Desktop), Ok(())); checks += 1;
    assert_eq!(validate_bookmark("Local", "http://localhost:8080/", BookmarkPlacement::Folder(3)), Ok(())); checks += 1;
    for url in ["javascript:alert(1)", "data:text/html,hi", "file:///etc/passwd", "shell:rm"] {
        assert_eq!(validate_bookmark("x", url, BookmarkPlacement::Desktop), Err(BookmarkError::ForbiddenScheme));
    }
    checks += 1;
    assert_eq!(validate_bookmark("x", "https://user@example.com/", BookmarkPlacement::Desktop), Err(BookmarkError::BadUrl)); checks += 1;
    assert_eq!(validate_bookmark("x", "https://example.com/", BookmarkPlacement::Folder(0)), Err(BookmarkError::BadPlacement)); checks += 1;

    let mut rt=FolderTable::new(); seed_resources(&mut rt);
    let mut rlines=[ResourceLine::EMPTY;MAX_RESOURCE_LINES];
    assert_eq!(render_resources(&rt,&mut rlines),8); checks+=1;
    assert!(rlines[0].as_str().starts_with("resources: 7 entries guid=4f1bacd2")); checks+=1;
    assert!(rlines[6].as_str().contains("name=Settings")&&rlines[6].as_str().contains("read-only=true")); checks+=1;
    let mut nav=FileManagerNav::new();
    assert_eq!(nav.open(&rt,1,Click::Primary),NavAction::Launch(1)); checks+=1;
    assert_eq!(nav.open(&rt,1,Click::Context),NavAction::OpenResources(1)); checks+=1;
    assert_eq!(nav.back(),Some(0)); checks+=1;
    let mut ws=WindowSet::new();
    let wa=ws.open(10).unwrap(); let wb=ws.open(10).unwrap(); let wc=ws.open(11).unwrap();
    assert_eq!(ws.taskbar_count(),3); checks+=1;
    assert!(ws.minimise(wc)); assert_eq!(ws.active(),Some(wb)); checks+=1;
    assert!(ws.focus(wa)); assert_eq!(ws.active(),Some(wa)); checks+=1;
    assert!(context_menu_items(ResourceKind::SystemWebApp)&menu::DELETE==0); checks+=1;
    assert!(context_menu_choose(ResourceKind::Document,menu::RENAME)); checks+=1;
    assert!(!context_menu_choose(ResourceKind::SystemWebApp,menu::DELETE)); checks+=1;
    let mut nav10=FileManagerNav::new(); let mut ws10=WindowSet::new();
    assert_eq!(desktop_dispatch(Surface::Desktop,&t,&mut nav10,&mut ws10,1,Click::Primary),DispatchAction::Launch(1)); checks+=1;
    assert_eq!(desktop_dispatch(Surface::Desktop,&t,&mut nav10,&mut ws10,1,Click::Context),DispatchAction::OpenResources(1)); checks+=1;
    assert_eq!(desktop_dispatch(Surface::FileManager,&t,&mut nav10,&mut ws10,1,Click::Context),DispatchAction::ShowMenu(1)); checks+=1;
    let win10=ws10.active().unwrap();
    assert_eq!(desktop_dispatch(Surface::Taskbar,&t,&mut nav10,&mut ws10,win10,Click::Primary),DispatchAction::Minimise(win10)); checks+=1;
    assert_eq!(desktop_dispatch(Surface::Taskbar,&t,&mut nav10,&mut ws10,win10,Click::Primary),DispatchAction::Restore(win10)); checks+=1;

    // ---- Round 28: creation gate, immutability, menu,
    // dispatch, crash-name roundtrip, bookmark hardening.
    // Jeff boundary method: limit-1/limit/limit+1, seeded
    // random (LCG, deterministic) 3 in the good range,
    // 2 above / 2 below, storage-type extremes + halfway.
    let mut g = FolderTable::new();
    // Top level is gated too (was: any actor, any kind).
    assert_eq!(g.add(0, ResourceKind::SystemWebApp, "FakeSettings", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.add(0, ResourceKind::AbSlot, "SlotB", Actor::OtherApp), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.add(0, ResourceKind::CrashDump, "crash-9-g1-t1-panic", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.add(0, ResourceKind::Device, "FakeDev", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.add(0, ResourceKind::Document, "Doc", Actor::OtherApp), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.add(0, ResourceKind::Document, "Doc", Actor::Supervisor), Err(FolderError::ReadOnly)); checks += 1;
    let gapp = g.add(0, ResourceKind::InstalledApp, "Notes", Actor::User).unwrap(); checks += 1;
    assert_eq!(g.add(gapp, ResourceKind::CrashDump, "crash-1-g1-t5-panic", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    let gfold = g.add(0, ResourceKind::Folder, "Stuff", Actor::User).unwrap(); checks += 1;
    assert_eq!(g.add(gfold, ResourceKind::SystemWebApp, "FakePaint", Actor::User), Err(FolderError::ReadOnly)); checks += 1;
    // Owning app creates its own data inside its app folder.
    assert!(g.add(gapp, ResourceKind::AppData, "data", Actor::OwningApp).is_ok()); checks += 1;
    assert!(g.add(gapp, ResourceKind::GameSave, "save1", Actor::OwningApp).is_ok()); checks += 1;
    // Existing crash dump is immutable, even to supervisor.
    let gdump = g.add(gapp, ResourceKind::CrashDump, "crash-1-g1-t9-fault", Actor::Supervisor).unwrap(); checks += 1;
    assert_eq!(g.add(gdump, ResourceKind::Document, "extra", Actor::Supervisor), Err(FolderError::ReadOnly)); checks += 1;
    // Supervisor writes dumps into the app, but does not
    // rename/remove the app itself.
    assert_eq!(g.rename(gapp, "Renamed", Actor::Supervisor), Err(FolderError::ReadOnly)); checks += 1;
    assert_eq!(g.remove(gapp, Actor::Supervisor), Err(FolderError::ReadOnly)); checks += 1;
    // may_create matrix spot checks, every actor.
    for actor in [Actor::User, Actor::OwningApp, Actor::OtherApp, Actor::Supervisor, Actor::SignedUpdate] {
        assert_eq!(may_create(ResourceKind::SystemWebApp, actor), actor == Actor::SignedUpdate);
        assert_eq!(may_create(ResourceKind::CrashDump, actor), actor == Actor::Supervisor);
        assert_eq!(may_create(ResourceKind::InstalledApp, actor), matches!(actor, Actor::User | Actor::SignedUpdate));
        checks += 3;
    }
    // Menu: crash/backup delete offered, rename/copy not;
    // system entries still no delete.
    assert!(context_menu_choose(ResourceKind::CrashDump, menu::DELETE)); checks += 1;
    assert!(context_menu_choose(ResourceKind::Backup, menu::DELETE)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::CrashDump, menu::RENAME)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::Backup, menu::COPY)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::AbSlot, menu::DELETE)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::Device, menu::DELETE)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::Document, 0)); checks += 1;
    assert!(!context_menu_choose(ResourceKind::Document, 1 << 6)); checks += 1;
    // Remove refuses to orphan children.
    let mut o = FolderTable::new();
    let op = o.add(0, ResourceKind::Folder, "Parent", Actor::User).unwrap();
    let oc = o.add(op, ResourceKind::Document, "child", Actor::User).unwrap();
    assert_eq!(o.remove(op, Actor::User), Err(FolderError::Forbidden)); checks += 1;
    assert_eq!(o.remove(oc, Actor::User), Ok(())); checks += 1;
    assert_eq!(o.remove(op, Actor::User), Ok(())); checks += 1;
    assert_eq!(o.count(), 0); checks += 1;
    // Table capacity boundary: 63/64 fill, 65th refused,
    // remove frees a slot (id still monotonic).
    let mut cap = FolderTable::new();
    let mut last_id = 0;
    for i in 0..64u32 {
        let mut nm = [0u8; 8];
        nm[0] = b'n';
        nm[1] = b'0' + (i / 10) as u8;
        nm[2] = b'0' + (i % 10) as u8;
        last_id = cap.add(0, ResourceKind::Folder, core::str::from_utf8(&nm[..3]).unwrap(), Actor::User).unwrap();
    }
    assert_eq!(cap.count(), 64); checks += 1;
    assert_eq!(folder_count(&cap), 64); checks += 1;
    assert_eq!(cap.add(0, ResourceKind::Folder, "overflow", Actor::User), Err(FolderError::TableFull)); checks += 1;
    assert_eq!(cap.remove(last_id, Actor::User), Ok(())); checks += 1;
    let reused = cap.add(0, ResourceKind::Folder, "overflow", Actor::User).unwrap();
    assert!(reused > last_id); checks += 1;
    assert_eq!(cap.count(), 64); checks += 1;
    // Render after slot reuse: still 65 lines, count exact.
    let mut caplines = [ResourceLine::EMPTY; MAX_RESOURCE_LINES];
    assert_eq!(render_resources(&cap, &mut caplines), 65); checks += 1;
    assert!(caplines[0].as_str().starts_with("resources: 64 entries")); checks += 1;
    // Name length boundary 63/64/65 (MAX_NAME now 64 so a
    // 55-byte maximal crash name fits) + 1-char + empty.
    for (len, ok) in [(0usize, false), (1, true), (63, true), (64, true), (65, false), (128, false)] {
        let s = "a".repeat(len);
        assert_eq!(valid_entry_name(&s), ok, "name len {len}");
        checks += 1;
    }
    assert!(!valid_entry_name("SYSTEM")); checks += 1;
    assert!(!valid_entry_name("Crash-Dumps")); checks += 1;
    assert!(valid_entry_name("systems")); checks += 1;
    assert!(!valid_entry_name(" lead")); checks += 1;
    assert!(!valid_entry_name("trail ")); checks += 1;
    assert!(!valid_entry_name("a\\b")); checks += 1;
    assert!(!valid_entry_name("a:b")); checks += 1;
    assert!(!valid_entry_name("a\u{7f}b")); checks += 1;
    // Crash-name roundtrip at storage extremes + halfway +
    // the 10^19 digit boundary (was: generated, unparseable).
    for (app_id, gen_, tick) in [
        (0u32, 0u32, 0u64), (1, 1, 1),
        (u32::MAX, u32::MAX, u64::MAX),
        (u32::MAX - 1, u32::MAX / 2, u64::MAX - 1),
        (u32::MAX / 2, 7, u64::MAX / 2),
        (7, 3, 9_999_999_999_999_999_999),
        (7, 3, 10_000_000_000_000_000_000),
    ] {
        let mut b = [0u8; 64];
        let n = crash_dump_name(app_id, gen_, tick, crash_cause::WATCHDOG_HANG, &mut b).unwrap();
        let s = core::str::from_utf8(&b[..n]).unwrap();
        assert_eq!(parse_crash_dump_name(s), Some((app_id, gen_, tick, crash_cause::WATCHDOG_HANG)), "{s}");
        assert!(valid_entry_name(s), "crash name fits entry: {s}");
        checks += 2;
    }
    // Seeded-random roundtrips (deterministic LCG).
    let mut rng: u64 = 0x243f6a8885a308d3;
    for _ in 0..3 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let app_id = (rng >> 32) as u32;
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let tick = rng;
        let mut b = [0u8; 64];
        let n = crash_dump_name(app_id, 3, tick, crash_cause::FAULT, &mut b).unwrap();
        assert_eq!(parse_crash_dump_name(core::str::from_utf8(&b[..n]).unwrap()),
                   Some((app_id, 3, tick, crash_cause::FAULT)));
        checks += 1;
    }
    // Above/below: causes 3/4/u32::MAX refused, parse
    // overflow and alias forms refused.
    for cause in [3u32, 4, u32::MAX] {
        assert_eq!(crash_dump_name(1, 1, 1, cause, &mut buf), None);
        checks += 1;
    }
    assert_eq!(parse_crash_dump_name("crash-1-g1-t18446744073709551616-panic"), None); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-4294967296-g1-t1-panic"), None); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-1-g01-t1-panic"), None); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-1-g1-t01-panic"), None); checks += 1;
    assert_eq!(parse_crash_dump_name("crash-1-g1-t1-PANIC"), None); checks += 1;
    // Buffer boundary: exact-1 / exact / exact+1.
    let mut exact = [0u8; 23];
    assert_eq!(crash_dump_name(7, 3, 12345, crash_cause::PANIC, &mut exact), Some(23)); checks += 1;
    let mut short = [0u8; 22];
    assert_eq!(crash_dump_name(7, 3, 12345, crash_cause::PANIC, &mut short), None); checks += 1;
    let mut empty_buf: [u8; 0] = [];
    assert_eq!(crash_dump_name(7, 3, 12345, crash_cause::PANIC, &mut empty_buf), None); checks += 1;
    // GUID boundary 35/36/37 + uppercase refused.
    let guid28 = "4f1bacd2-7512-51ed-b4a5-00bbadb07275";
    assert!(!valid_guid(&guid28[..35])); checks += 1;
    assert!(valid_guid(guid28)); checks += 1;
    assert!(!valid_guid(&format!("{guid28}0"))); checks += 1;
    assert!(!valid_guid("4F1BACD2-7512-51ed-b4a5-00bbadb07275")); checks += 1;
    // Manifest boundaries: version 0/1/MAX, unknown cap bit,
    // every forbidden/unknown combination refused.
    let mut m = settings_m; m.version = 0;
    assert_eq!(validate_manifest(&m), Err(ManifestError::ZeroVersion)); checks += 1;
    m = settings_m; m.version = u32::MAX;
    assert_eq!(validate_manifest(&m), Ok(())); checks += 1;
    m = settings_m; m.caps = syscap::ALLOWED;
    assert_eq!(validate_manifest(&m), Ok(())); checks += 1;
    m = settings_m; m.caps = syscap::ALLOWED | (1 << 7);
    assert_eq!(validate_manifest(&m), Err(ManifestError::UnknownCap)); checks += 1;
    m = settings_m; m.caps = u32::MAX;
    assert_eq!(validate_manifest(&m), Err(ManifestError::ForbiddenCap)); checks += 1;
    m = settings_m; m.bundled = false;
    assert_eq!(validate_manifest(&m), Err(ManifestError::NotBundled)); checks += 1;
    m = settings_m; m.name = Name::EMPTY;
    assert_eq!(validate_manifest(&m), Err(ManifestError::BadName)); checks += 1;
    // Bookmark boundaries: title 63/64/65, port
    // 0/1/65535/65536, DEL, host label shapes, scheme case.
    for (len, ok) in [(63usize, true), (64, true), (65, false)] {
        let title = "t".repeat(len);
        assert_eq!(validate_bookmark(&title, "https://example.com/", BookmarkPlacement::Desktop).is_ok(), ok);
        checks += 1;
    }
    for (url, ok) in [
        ("https://example.com:0/", false),
        ("https://example.com:1/", true),
        ("https://example.com:65535/", true),
        ("https://example.com:65536/", false),
        ("https://example.com:99999/", false),
        ("https://example.com:abc/", false),
        ("https://example.com:/", false),
        ("https://example.com:080/", true),
        ("HTTPS://example.com/", true),
        ("Http://example.com/", true),
        ("https://example.com/\u{7f}", false),
        ("https://example..com/", false),
        ("https://exa_mple.com/", false),
        ("https://-example.com/", false),
        ("https://example-.com/", false),
        ("https://example.com-/", false),
        ("https://a.b/", true),
        ("http://localhost/", true),
        ("http://localhost:65535/x?y#z", true),
    ] {
        assert_eq!(validate_bookmark("x", url, BookmarkPlacement::Desktop).is_ok(), ok, "{url}");
        checks += 1;
    }
    // URL length boundary 255/256/257.
    for (total, ok) in [(255usize, true), (256, true), (257, false)] {
        let base = "https://example.com/";
        let url = format!("{base}{}", "p".repeat(total - base.len()));
        assert_eq!(url.len(), total);
        assert_eq!(validate_bookmark("x", &url, BookmarkPlacement::Desktop).is_ok(), ok);
        checks += 1;
    }
    // Dispatch: desktop right-click plain folder = menu,
    // launchable = Resources; full window set = Deny.
    let mut nav28 = FileManagerNav::new();
    let mut ws28 = WindowSet::new();
    assert_eq!(desktop_dispatch(Surface::Desktop, &rt, &mut nav28, &mut ws28, 3, Click::Context), DispatchAction::ShowMenu(3)); checks += 1;
    assert_eq!(desktop_dispatch(Surface::Desktop, &rt, &mut nav28, &mut ws28, 1, Click::Context), DispatchAction::OpenResources(1)); checks += 1;
    let mut full = WindowSet::new();
    for i in 0..12u32 { assert!(full.open(10 + i).is_some()); }
    checks += 1;
    assert_eq!(full.open(99), None); checks += 1;
    assert_eq!(full.taskbar_count(), 12); checks += 1;
    let mut navfull = FileManagerNav::new();
    assert_eq!(desktop_dispatch(Surface::Desktop, &rt, &mut navfull, &mut full, 1, Click::Primary), DispatchAction::Deny); checks += 1;
    // Window focus miss does not disturb active; close frees.
    assert!(!full.focus(9999)); checks += 1;
    assert!(full.active().is_some()); checks += 1;
    // Forged ResourceLine len clamps, never panics.
    let mut forged = ResourceLine::EMPTY;
    forged.len = usize::MAX;
    assert_eq!(forged.as_str().len(), RESOURCE_LINE_LEN); checks += 1;
    // Nav history boundary: 16 pushes kept, back unwinds.
    let mut deep = FileManagerNav::new();
    for _ in 0..20 {
        assert_eq!(deep.open(&rt, 3, Click::Primary), NavAction::OpenFolder(3));
    }
    checks += 1;
    let mut backs = 0;
    while deep.back().is_some() { backs += 1; }
    assert_eq!(backs, 16); checks += 1;
    println!("folder-model differential: {checks}/{checks} checks passed");
}
