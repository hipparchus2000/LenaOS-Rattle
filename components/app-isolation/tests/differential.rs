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
    println!("app-isolation differential: {checks}/{checks} passed");
}
