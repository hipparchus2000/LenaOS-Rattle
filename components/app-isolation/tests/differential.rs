// Differential vectors for app-isolation. UNVERIFIED as Rattle.
// Recipe: strip ensures lines from ../src/lib.rt, append this file
// (minus this header's include note) and run with rustc --edition 2021.
// The harness in the slice report does exactly that mechanically.
fn main() {
    let mut checks = 0;
    let mut s = Supervisor::new();
    let a = s.spawn(DomainKind::BrowserTab, -1, cap::NETWORK, 0);
    let b = s.spawn(DomainKind::BrowserTab, -1, cap::NETWORK, 0);
    assert_eq!(s.on_crash(a, CrashCause::Panic, 10), Action::ShowCrashPage); checks += 1;
    assert_eq!(s.state(b), Some(DomainState::Running)); checks += 1;
    let app = s.spawn(DomainKind::App, -1, cap::FILES_OWN, 0);
    assert_eq!(s.on_crash(app, CrashCause::Panic, 0), Action::RestartAt(100)); checks += 1;
    assert!(s.restart(app, 100)); checks += 1;
    assert_eq!(s.on_crash(app, CrashCause::Fault, 100), Action::RestartAt(300)); checks += 1;
    assert!(s.restart(app, 300)); checks += 1;
    assert_eq!(s.on_crash(app, CrashCause::Panic, 300), Action::RestartAt(700)); checks += 1;
    assert!(s.restart(app, 700)); checks += 1;
    assert_eq!(s.on_crash(app, CrashCause::Panic, 700), Action::Quarantine); checks += 1;
    assert!(s.reset_quarantine(app, 800)); checks += 1;
    let child = s.spawn(DomainKind::BrowserTab, app, cap::FILES_OWN | cap::CAMERA, 0);
    assert_eq!(s.caps(child), cap::FILES_OWN); checks += 1;
    assert!(!s.may(child, cap::CAMERA)); checks += 1;
    s.heartbeat(b, 9000); s.heartbeat(child, 9000);
    assert_eq!(s.watchdog_sweep(10000, 5000), 1); checks += 1;

    let mut sh = ShellIsolation::new();
    assert!(sh.open(10, DomainKind::BrowserTab, 0, cap::NETWORK, 0)); checks += 1;
    assert!(sh.open(11, DomainKind::BrowserTab, 0, cap::NETWORK, 0)); checks += 1;
    assert_eq!(sh.route_crash(10, CrashCause::Panic, 5), ShellEvent::CrashPage { object: 10 }); checks += 1;
    assert!(sh.crash_page(10).unwrap().can_reload); checks += 1;
    assert!(sh.crash_page(11).is_none()); checks += 1;
    assert!(sh.reload_tab(10, 6)); checks += 1;
    assert!(sh.open(20, DomainKind::App, 0, cap::FILES_OWN, 0)); checks += 1;
    assert_eq!(sh.route_crash(20, CrashCause::Panic, 0), ShellEvent::RestartScheduled { object: 20, at: 100 }); checks += 1;
    assert_eq!(sh.tick(99, 1_000_000).0, 0); checks += 1;
    assert_eq!(sh.tick(100, 1_000_000).1[0], 20); checks += 1;
    assert_eq!(plan_driver_recovery(CrashCause::Fault, 3).steps, driver_step::ALL); checks += 1;
    assert!(!driver_may_restart(driver_step::MASK_INTERRUPTS)); checks += 1;
    assert!(driver_may_restart(driver_step::MASK_INTERRUPTS | driver_step::QUIESCE_DMA | driver_step::RESET_DEVICE)); checks += 1;

    let mut a = AddressSpace::new(1, 1);
    assert_eq!(a.map(0x1000, 4, perm::READ|perm::EXEC), Ok(())); checks += 1;
    assert_eq!(a.map(0x9000, 1, perm::WRITE|perm::EXEC), Err(MapError::WriteExec)); checks += 1;
    assert_eq!(a.map(0x2000, 1, perm::READ), Err(MapError::Overlap)); checks += 1;
    assert!(a.map_guard(0x9000).is_ok()); checks += 1;
    assert!(!a.may_access(0x9000, perm::READ)); checks += 1;
    assert!(a.may_access(0x1000, perm::EXEC)); checks += 1;
    a.reset_for_generation(2);
    assert_eq!(a.region_count(), 0); checks += 1;
    let mut r = IpcRing::new(1);
    for i in 0..RING_SLOTS as u64 { assert!(r.push(IpcMsg{kind:1,generation:1,words:[i,0,0,0]})); }
    checks += 1;
    assert!(!r.push(IpcMsg{kind:1,generation:1,words:[99,0,0,0]})); checks += 1;
    let mut out=[IpcMsg::EMPTY;4];
    assert_eq!(r.drain(&mut out,4),4); checks += 1;
    r.peer_restarted(2);
    assert!(r.push(IpcMsg{kind:2,generation:2,words:[7,0,0,0]})); checks += 1;
    assert_eq!(r.pop().unwrap().words[0],7); checks += 1;
    assert_eq!(r.dropped_stale,12); checks += 1;
    let mut s2=Supervisor::new();
    let app2=s2.spawn(DomainKind::App,-1,cap::SETTINGS,0);
    let mut b=CapabilityBroker::new();
    assert_eq!(b.decide(&s2,app2,Intent::SettingsGet,false),BrokerDecision::Allow); checks += 1;
    assert_eq!(b.decide(&s2,app2,Intent::SettingsSet,false),BrokerDecision::DenyNeedsConfirm); checks += 1;
    assert_eq!(b.decide(&s2,app2,Intent::CameraUse,true),BrokerDecision::DenyNoCap); checks += 1;
    assert_eq!(b.decide(&s2,app2,Intent::WidenCaps,true),BrokerDecision::DenySelfWiden); checks += 1;
    let mut dumps=CrashDumpRing::new();
    assert_eq!(dumps.route_and_dump(&mut sh,11,CrashCause::Panic,50),ShellEvent::CrashPage{object:11}); checks += 1;
    assert_eq!(dumps.latest_for_object(11).unwrap().cause,CrashCause::Panic); checks += 1;
    assert_eq!(dumps.record(0,99,DomainKind::App,CrashCause::CleanExit,1,7,0,Action::None),0); checks += 1;
    for i in 0..40u64 { dumps.record(1,20,DomainKind::App,CrashCause::Panic,1,100+i,0,Action::None); }
    assert_eq!(dumps.stored(),MAX_DUMPS); checks += 1;
    assert!(dumps.overwritten>0); checks += 1;
    println!("app-isolation differential: {checks}/{checks} passed");
}
