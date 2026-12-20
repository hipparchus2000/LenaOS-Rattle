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

    assert_eq!(pte_flags(perm::WRITE|perm::EXEC,true),None); checks+=1;
    assert_eq!(pte_flags(perm::GUARD,true),Some(0)); checks+=1;
    let mut pt=ArchPageTables::new();
    assert!(pt.register(1,0x100000,1)); checks+=1;
    assert!(pt.register(2,0x200000,1)); checks+=1;
    assert!(pt.switch_plan(1,2).unwrap().flush_tlb); checks+=1;
    assert_eq!(pt.teardown(2),Some(0x200000)); checks+=1;
    let mut s3=Supervisor::new();
    let tab3=s3.spawn(DomainKind::BrowserTab,-1,cap::NETWORK,0);
    let mut broker3=CapabilityBroker::new();
    let mut ch=BrowserTabChannel::new(10,tab3,1);
    assert_eq!(ch.send_intent(&mut broker3,&s3,Intent::NetworkFetch,7,false),BrokerDecision::Allow); checks+=1;
    assert_eq!(ch.send_intent(&mut broker3,&s3,Intent::CameraUse,0,true),BrokerDecision::DenyNoCap); checks+=1;
    assert!(ch.send_frame(800,600,0x4000)); checks+=1;
    assert_eq!(ch.poll_intent(),Some((Intent::NetworkFetch,7))); checks+=1;
    assert_eq!(ch.poll_intent(),None); checks+=1;
    assert_eq!(ch.last_frame,Some((800,600,0x4000))); checks+=1;
    let mut io=Iommu::new();
    assert!(io.map_dma(5,3,0x10000,0x800000,4,true,1)); checks+=1;
    assert!(!io.map_dma(5,3,0x12000,0x900000,1,true,1)); checks+=1;
    assert_eq!(io.translate(5,0x11234,true),Some(0x801234)); checks+=1;
    assert_eq!(io.revoke_domain(3),1); checks+=1;
    assert_eq!(io.translate(5,0x10000,false),None); checks+=1;
    let mut t=CrashTelemetry::new();
    dumps.record(1,11,DomainKind::BrowserTab,CrashCause::Panic,1,60,0,Action::ShowCrashPage);
    t.observe(&dumps.latest_for_object(11).unwrap());
    assert_eq!(t.total_crashes(),1); checks+=1;
    assert!(crash_ui_row(&dumps.latest_for_object(11).unwrap()).can_reload); checks+=1;
    let mut f=[0u8;INTENT_FRAME_LEN];
    encode_intent_frame(Intent::SettingsSet,99,true,&mut f);
    assert_eq!(decode_intent_frame(&f),Some((Intent::SettingsSet,99,true))); checks+=1;
    let r1=fuzz_intent_frames(0xC0FFEE,2000);
    assert_eq!(r1,fuzz_intent_frames(0xC0FFEE,2000)); checks+=1;
    assert_eq!(r1.accepted+r1.rejected,2000); checks+=1;

    // Slice 6: CR3/VT-d/rollback/grants/backup/shell-status.
    assert_eq!(cr3_value(0x100000,0,false),Some(0x100000)); checks+=1;
    assert_eq!(cr3_value(0x100000,3,true),Some(0x100003)); checks+=1;
    assert_eq!(cr3_value(0x1234,0,false),None); checks+=1;
    let plan6=SwitchPlan{cr3:0x200000,asid:0,flush_tlb:true};
    assert_eq!(validate_switch(&plan6,false),Ok(0x200000)); checks+=1;
    assert_eq!(vtd_gcmd(true,true,false),vtd::GCMD_TE|vtd::GCMD_SRTP); checks+=1;
    assert!(vtd_translation_enabled(vtd::GSTS_TES)); checks+=1;
    assert_eq!(vtd_rtaddr(0x300000),Some(0x300000)); checks+=1;
    let mut b=[0u8;64]; b[0..4].copy_from_slice(b"DMAR");
    b[4..8].copy_from_slice(&64u32.to_le_bytes()); b[36]=39;
    b[50..52].copy_from_slice(&16u16.to_le_bytes()); b[52]=1;
    b[56..64].copy_from_slice(&0xFED90000u64.to_le_bytes());
    assert_eq!(parse_dmar(&b).unwrap().register_base,0xFED90000); checks+=1;
    assert_eq!(parse_dmar(&b[..40]),None); checks+=1;
    let mut rb=UpdateRollback::new();
    assert_eq!(rb.begin_update(),Some(Slot::B)); checks+=1;
    assert_eq!(rb.boot_decision(),BootDecision::BootPending{attempt:1}); checks+=1;
    assert!(rb.mark_boot_good()&&rb.active==Slot::B); checks+=1;
    let mut rb2=UpdateRollback::new(); rb2.begin_update();
    for _ in 0..MAX_BOOT_ATTEMPTS { rb2.boot_decision(); }
    assert_eq!(rb2.boot_decision(),BootDecision::Rollback); checks+=1;
    let mut g=GrantSet::new();
    assert!(g.grant(7,cap::NETWORK,0,false)); checks+=1;
    assert!(!g.grant(7,cap::CAMERA,0,false)); checks+=1;
    assert!(g.grant(7,cap::CAMERA,1000,true)); checks+=1;
    assert_eq!(g.caps_for(7,1000),0); checks+=1;
    assert_eq!(g.spawn_caps(7,cap::NETWORK|cap::DEVICE,0),cap::NETWORK); checks+=1;
    let entries=[BackupEntry{path_hash:11,size:100,hash64:22,secret:false,category:1},
                 BackupEntry{path_hash:12,size:50,hash64:23,secret:true,category:2}];
    let sum=backup_manifest_checksum(&entries);
    let pr=plan_restore(&entries,sum,false,false).unwrap();
    assert_eq!((pr.files,pr.skipped_secrets),(1,1)); checks+=1;
    assert_eq!(plan_restore(&entries,sum^1,false,false),Err(RestoreError::BadManifest)); checks+=1;
    let mut lines=[StatusLine::EMPTY;MAX_STATUS_LINES];
    let broker6=CapabilityBroker::new();
    let n=render_isolation_status(&sh,&dumps,&broker6,&mut lines);
    assert!(n>=2&&lines[0].as_str().starts_with("isolation:")); checks+=1;
    let report=boot_selftest(0x100000);
    assert_eq!(report.passed,report.checks); checks+=1;
    println!("app-isolation differential: {checks}/{checks} passed");
}
