// Differential vectors for folder-model. UNVERIFIED as Rattle.
// Recipe: strip ensures lines from ../src/lib.rt, append this file
// and run with rustc --edition 2021. The harness in the slice
// report does exactly that mechanically. Mirrors the LenaOS unit
// tests in kernel/src/common/process/folder_model.rs.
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
    println!("folder-model differential: {checks}/{checks} checks passed");
}
