// Differential vectors for app-isolation. UNVERIFIED as Rattle.
// Round 36 (21 Dec 2026): audit fixes pinned at the end
// (spawn parent/caps/generation, driver tick gate, watchdog
// backoff, address-space perms, arch root aliasing, channel
// generation/WidenCaps truncation, IOMMU/DMAR, grant expiry
// split, backup checksum/executor, status object ids/UTF-8,
// PML4 reserved bits, VT-d FPD/certify bus binding, tab
// reload-active focus, DMA inventory/window/mapping bounds).
// Pre-round the differential failed: execute_live_switch
// returned ReadbackMismatch, not HostStub (round-7 stubbing
// left the CR3 bodies live over no-op load/read).
// Recipe: strip ensures lines + Drop derives + targets line
// from ../src/lib.rt, append this file, rustc --edition 2021
// -O -C overflow-checks=on. Jeff boundary method throughout.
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
    assert_eq!(g.caps_for(7,1000),cap::NETWORK); checks+=1; // round36: expiry merge pin corrected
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

    // Slice 7: live domain roots (kernel half shared, tab first)
    // + VT-d root/context/second-level tables, gated enable.
    let mut kernel=[0u64;PML4_ENTRIES];
    kernel[256]=0x100000|pte::PRESENT|pte::WRITABLE;
    kernel[511]=0x110000|pte::PRESENT;
    kernel[0]=0x120000|pte::PRESENT|pte::USER;
    let mut user=[0u64;KERNEL_HALF_START];
    user[0]=0x200000|pte::PRESENT|pte::USER|pte::WRITABLE;
    let root7=build_domain_root(&kernel,&user).unwrap();
    assert_eq!(root7[256],kernel[256]); checks+=1;
    assert_eq!(root7[0],user[0]); checks+=1;
    assert_eq!(validate_domain_root(&root7,&kernel),Ok(1)); checks+=1;
    let mut bad7=root7; bad7[256]|=pte::USER;
    assert_eq!(validate_domain_root(&bad7,&kernel),Err(RootError::KernelHalfDiffers)); checks+=1;
    assert_eq!(build_domain_root(&[0;PML4_ENTRIES],&user),Err(RootError::KernelHalfEmpty)); checks+=1;
    let mut stale7=user; stale7[3]=0x200000;
    assert_eq!(build_domain_root(&kernel,&stale7),Err(RootError::StaleNonPresentEntry)); checks+=1;
    let mut root7b=root7;
    assert_eq!(install_user_pml4(&mut root7b,0x8000000000,0x210000,true,false),Ok(1)); checks+=1;
    assert_eq!(install_user_pml4(&mut root7b,0xFFFF800000000000,0x210000,true,true),Err(RootError::UserIndexOutOfRange)); checks+=1;
    let tab7=certify_domain_root(1,DomainKind::BrowserTab,1,0x300000,&root7,&kernel).unwrap();
    let drv7=certify_domain_root(2,DomainKind::Driver,1,0x310000,&root7,&kernel).unwrap();
    let mut gate7=LiveSwitchGate::new();
    assert_eq!(live_switch_plan(&drv7,0x100000,false,&mut gate7),Err(LiveSwitchError::NotYetAllowed)); checks+=1;
    let plan7=live_switch_plan(&tab7,0x100000,false,&mut gate7).unwrap();
    assert_eq!((plan7.cr3,plan7.prev_cr3),(0x300000,0x100000)); checks+=1;
    assert_eq!(unsafe{execute_live_switch(&plan7,&mut gate7)},Err(LiveSwitchError::HostStub)); checks+=1;
    assert!(!gate7.tab_proven); checks+=1;
    gate7.tab_proven=true;
    assert!(live_switch_plan(&drv7,0x100000,true,&mut gate7).is_ok()); checks+=1;
    assert_eq!(pml4_index(0xFFFF800000100000),KERNEL_HALF_START); checks+=1;
    assert!(va_is_low_canonical(0x7FFFFFFFFFF0)&&va_is_high_canonical(0xFFFF800000000000)); checks+=1;

    let mut vroot=VtdRootTable::new();
    assert_eq!(vroot.validate(),Err(VtdTableError::EmptyRootTable)); checks+=1;
    assert!(vroot.set_bus(0,0x400000).is_ok()); checks+=1;
    assert_eq!(vroot.set_bus(0,0x410000),Err(VtdTableError::EntryOccupied)); checks+=1;
    assert_eq!(vroot.validate(),Ok(1)); checks+=1;
    let mut vctx=VtdContextTable::new();
    assert!(vctx.set_device(0x18,0x500000,VtdAddressWidth::Aw48,4).is_ok()); checks+=1;
    assert_eq!(vctx.validate(),Ok(1)); checks+=1;
    assert!(vctx.has_domain(4)&&!vctx.has_domain(5)); checks+=1;
    let mut vpt=vctx; vpt.entries[0x18*2]|=0b01<<2;
    assert_eq!(vpt.validate(),Err(VtdTableError::ReservedBitsSet)); checks+=1;
    assert!(vtd_context_entry(0x500000,VtdAddressWidth::Aw48,0,false).is_none()); checks+=1;
    assert_eq!(vtd_sl_pte(0x800000,true,false),Some(0x800001)); checks+=1;
    assert_eq!(vtd_sl_pte(0x800000,false,true),None); checks+=1;
    assert_eq!(vtd_sl_index(0x10000,1),Some(0x10)); checks+=1;
    let mut slt=[0u64;PML4_ENTRIES];
    assert_eq!(install_sl_entry(&mut slt,0x10000,1,0x800000,true,true,true),Ok(0x10)); checks+=1;
    assert_eq!(slt[0x10],0x800000|0b11); checks+=1;
    let mut assign=DriverDomainAssignments::new();
    assert_eq!(assign.assign(0,0x18,3,1),Some(4)); checks+=1;
    assert_eq!(assign.assign(0,0x18,5,1),None); checks+=1;
    assert_eq!(certify_vtd_tables(0x3F0000,&vroot,&[vctx],&assign,false,false),Err(VtdTableError::DomainWithoutMapping)); checks+=1;
    assert!(assign.note_mapping(0,0x18)); checks+=1;
    assert_eq!(certify_vtd_tables(0x3F0000,&vroot,&[],&assign,false,false),Err(VtdTableError::ContextTableCountMismatch)); checks+=1;
    assert_eq!(certify_vtd_tables(0x3F0000,&vroot,&[vctx],&assign,true,false),Err(VtdTableError::UnassignedDevicesNotIsolated)); checks+=1;
    let proof=certify_vtd_tables(0x3F0000,&vroot,&[vctx],&assign,true,true).unwrap();
    assert_eq!((proof.buses_with_context(),proof.context_entries(),proof.driver_devices(),proof.sl_mappings()),(1,1,1,1)); checks+=1;
    assert!(!unsafe{vtd_enable_translation_proven(0xFED90000,&proof,100)}); checks+=1;
    assert_eq!(assign.revoke_domain(3),1); checks+=1;
    assert_eq!(vtd_ccmd_domain_invalidate(4)>>61,0b110); checks+=1;
    assert_eq!(VTD_ENABLE_SEQUENCE[6],VtdEnableStep::CheckFaults); checks+=1;
    let cap8=0xd2008c22260206u64;
    assert_eq!(vtd_aw_from_cap(cap8),Some(VtdAddressWidth::Aw39)); checks+=1;
    assert_eq!(vtd_aw_from_cap(0),None); checks+=1;
    let fr=decode_vtd_fault_record((1u64<<63)|(1u64<<62)|(5u64<<40)|0x18,0xDEAD0000);
    assert!(fr.present&&fr.write&&fr.reason==5&&fr.source_id==0x18&&fr.iova==0xDEAD0000); checks+=1;
    assert_eq!(vtd_fault_record_index(0x300),3); checks+=1;
    assert!(!unsafe{vtd_disable_translation(0xFED90000,10)}); checks+=1;
    assert!(!unsafe{vtd_read_fault(0xFED90000,cap8)}.present); checks+=1;
    let mut tr=TabRuntime::new();
    assert!(tr.register(1,0x100000,1)); checks+=1;
    assert!(tr.register(2,0x110000,1)); checks+=1;
    assert_eq!(tr.focus(1,1).unwrap().root_phys,0x100000); checks+=1;
    assert!(tr.focus(2,1).unwrap().flush_tlb); checks+=1;
    assert!(tr.focus(1,99).is_none()); checks+=1;
    assert_eq!(tr.reload(1,0x130000),Some(2)); checks+=1;
    assert!(tr.focus(1,2).is_some()); checks+=1;
    assert!(tr.close(1)); checks+=1;
    assert_eq!(vtd_permanent_decision(2,2,3,0,16),VtdPermanent::KeepEnabled); checks+=1;
    assert_eq!(vtd_permanent_decision(3,2,3,0,16),VtdPermanent::RollbackUnassigned); checks+=1;
    assert_eq!(vtd_permanent_decision(2,2,0,0,16),VtdPermanent::RollbackNoMappings); checks+=1;
    let mut fl=DmaFaultLog::new();
    assert_eq!(fl.on_fault(true,0x18,5,None,16),DmaFaultAction::ClearAndIsolate); checks+=1;
    assert_eq!(fl.on_fault(true,0xF8,6,Some(3),16),DmaFaultAction::ClearAndQuarantineDomain); checks+=1;
    assert!(pci_is_dma_capable(0x01,0x06,0)); checks+=1;
    assert!(!pci_is_dma_capable(0x06,0x01,0)); checks+=1;
    let mut inv=DmaInventory::new();
    assert!(inv.add(0,0xF8,0x01,0x06,0x4)); checks+=1;
    assert!(inv.add(0,0x10,0x02,0x00,0)); checks+=1;
    assert!(!inv.add(0,0xF8,0x01,0x06,0x4)); checks+=1;
    assert_eq!((inv.count,inv.buses_present()),(2,1)); checks+=1;
    let mut assign10=DriverDomainAssignments::new();
    assert_eq!(inv.assign_all(3,1,4,&mut assign10),(2,8)); checks+=1;
    assert_eq!(vtd_sl_pte_2m(0x200000,true,true),Some(0x200000|(1<<7)|0b11)); checks+=1;
    assert_eq!(vtd_sl_pte_2m(0x100000,true,true),None); checks+=1;
    assert_eq!(identity_window_gib(3<<30),3); checks+=1;
    let entries10=[BackupEntry{path_hash:11,size:10,hash64:1,secret:false,category:0},BackupEntry{path_hash:12,size:20,hash64:2,secret:true,category:0}];
    let sum10=backup_manifest_checksum(&entries10);
    let (mut ex10,step10)=RestoreExecutor::start(&entries10,sum10,false).unwrap();
    assert_eq!(step10,RestoreStep::TakeSnapshot); checks+=1;
    assert_eq!(ex10.applied_file(true),RestoreStep::Refused); checks+=1;
    assert_eq!(ex10.snapshot_done(),RestoreStep::Apply(0)); checks+=1;
    assert_eq!(ex10.applied_file(true),RestoreStep::Commit); checks+=1;
    assert_eq!(ex10.commit(),RestoreStep::Done); checks+=1;
    let mut rt10=TabRuntime::new(); rt10.register(1,0x100000,1); rt10.register(2,0x110000,1);
    assert_eq!(desktop_tab_focus(&mut rt10,1,1),FocusOutcome::Switched(1)); checks+=1;
    assert_eq!(desktop_tab_focus(&mut rt10,1,1),FocusOutcome::AlreadyActive); checks+=1;
    assert_eq!(desktop_tab_focus(&mut rt10,2,9),FocusOutcome::StaleRefused); checks+=1;
    assert_eq!(desktop_tab_focus(&mut rt10,7,1),FocusOutcome::UnknownTab); checks+=1;
    let mut inv11=DmaInventory::new();
    inv11.add(0,0xF8,0x01,0x06,0x4); inv11.add(0,0x10,0x02,0x00,0);
    inv11.add(0,0x18,0x0C,0x03,0);
    let mut wt11=DmaWindowTable::new(0x100000000,1<<30);
    assert_eq!(wt11.allocate_all(&inv11,4,1),3); checks+=1;
    let w0=wt11.get(0).unwrap(); let w1=wt11.get(1).unwrap();
    assert_ne!(w0.did,w1.did); checks+=1;
    assert!(w1.iova_base>=w0.iova_base+w0.size); checks+=1;
    assert_eq!(wt11.translate(w0.did,w0.iova_base+0x1000,true),Some(0x1000)); checks+=1;
    assert_eq!(wt11.translate(w0.did,w0.iova_base+w0.size,false),None); checks+=1;
    assert!(wt11.revoke(w0.did)); checks+=1;
    assert_eq!(wt11.translate(w0.did,w0.iova_base,false),None); checks+=1;
    assert_eq!(wt11.live_count(),2); checks+=1;
    let mut mt12=DmaMappingTable::new();
    let iova12=mt12.map(&wt11,5,0x800000,4,true).unwrap(); checks+=1;
    assert!(iova12>=0x100000000); checks+=1;
    assert_eq!(mt12.translate(5,iova12+0x1234,true),Some(0x801234)); checks+=1;
    assert_eq!(mt12.translate(4,iova12,false),None); checks+=1;
    assert_eq!(mt12.translate(5,iova12+0x4000,false),None); checks+=1;
    let i2=mt12.map(&wt11,5,0x900000,1,false).unwrap(); checks+=1;
    assert!(i2>=iova12+0x4000); checks+=1;
    assert_eq!(mt12.translate(5,i2,true),None); checks+=1;
    assert_eq!(mt12.map(&wt11,5,0x123,1,true),None); checks+=1;
    assert_eq!(mt12.map(&wt11,99,0x800000,1,true),None); checks+=1;
    assert!(mt12.unmap(5,iova12)); checks+=1;
    assert_eq!(mt12.translate(5,iova12,false),None); checks+=1;
    assert_eq!(mt12.revoke_driver(5),1); checks+=1;
    assert_eq!(mt12.live_count(),0); checks+=1;
    // Round 36 audit pins (Jeff boundary method: limit-1/
    // limit/limit+1, seeded random, type extremes).
    // Spawn: negative parent is not root; dead parent cannot
    // spawn; unknown cap bits never granted; slot reuse
    // generation monotonic.
    let mut s36=Supervisor::new();
    assert_eq!(s36.spawn(DomainKind::App,-2,cap::CAMERA,0),-1); checks+=1;
    let p36=s36.spawn(DomainKind::App,-1,cap::NETWORK|(1<<31),0);
    assert_eq!(s36.caps(p36),cap::NETWORK); checks+=1;
    assert!(!s36.may(p36,0)&&!s36.may(p36,1<<31)); checks+=1;
    s36.stop(p36);
    assert_eq!(s36.spawn(DomainKind::App,p36,cap::NETWORK,0),-1); checks+=1;
    let q36=s36.spawn(DomainKind::App,-1,cap::NETWORK,0);
    assert_eq!(q36,p36); checks+=1;
    assert_eq!(s36.generation(q36),2); checks+=1;
    s36.heartbeat(q36,1000); s36.heartbeat(q36,10);
    assert_eq!(s36.watchdog_sweep(1500,600),0); checks+=1;
    // Shell: driver not tick-restarted; restart_driver gated.
    let mut sh36=ShellIsolation::new();
    assert!(sh36.open(30,DomainKind::Driver,0,cap::DEVICE,0)); checks+=1;
    assert_eq!(sh36.route_crash(30,CrashCause::Panic,0),
        ShellEvent::RestartScheduled{object:30,at:100}); checks+=1;
    assert_eq!(sh36.tick(100,1_000_000).0,0); checks+=1;
    assert!(!sh36.restart_driver(30,driver_step::MASK_INTERRUPTS,100)); checks+=1;
    assert!(sh36.restart_driver(30,driver_step::MASK_INTERRUPTS
        |driver_step::QUIESCE_DMA|driver_step::RESET_DEVICE,100)); checks+=1;
    // Watchdog backoff escalates like route_crash backoff.
    let mut sh37=ShellIsolation::new();
    sh37.open(20,DomainKind::App,0,cap::NONE,0);
    sh37.route_crash(20,CrashCause::Panic,0); sh37.tick(100,1_000_000);
    sh37.route_crash(20,CrashCause::Panic,100); sh37.tick(300,1_000_000);
    sh37.tick(10_000,100); // watchdog crash 3: backoff 400
    assert_eq!(sh37.tick(10_399,1_000_000).0,0); checks+=1;
    assert_eq!(sh37.tick(10_400,1_000_000).0,1); checks+=1;
    // Address space: null page, zero/unknown/guard-combo perms.
    let mut a36=AddressSpace::new(1,1);
    assert!(a36.map(0,1,perm::READ).is_err()); checks+=1;
    assert!(a36.map(0x1000,1,0).is_err()); checks+=1;
    assert!(a36.map(0x1000,1,perm::READ|0x8000).is_err()); checks+=1;
    assert!(a36.map(0x1000,1,perm::READ|perm::GUARD).is_err()); checks+=1;
    assert_eq!(a36.map(0x1000,1,perm::READ),Ok(())); checks+=1;
    assert!(!a36.may_access(0x1000,0)); checks+=1;
    assert_eq!(pte_flags(perm::GUARD|perm::WRITE|perm::EXEC,true),None); checks+=1;
    // Arch roots: duplicate root frame / live replace refused.
    let mut pt36=ArchPageTables::new();
    assert!(pt36.register(1,0x10_0000,1)); checks+=1;
    assert!(!pt36.register(2,0x10_0000,1)); checks+=1;
    assert!(!pt36.register(1,0x20_0000,2)); checks+=1;
    assert_eq!(pt36.teardown(1),Some(0x10_0000)); checks+=1;
    assert!(pt36.register(1,0x20_0000,2)); checks+=1;
    // Channel: stale generation cannot speak; raw WidenCaps /
    // truncated intent codes dropped on poll.
    let mut s38=Supervisor::new();
    let tab36=s38.spawn(DomainKind::BrowserTab,-1,cap::NETWORK,0);
    let mut br36=CapabilityBroker::new();
    let mut ch36=BrowserTabChannel::new(10,tab36,99);
    assert_eq!(ch36.send_intent(&mut br36,&s38,Intent::NetworkFetch,1,false),
        BrokerDecision::DenyNotRunning); checks+=1;
    let mut ch37=BrowserTabChannel::new(11,tab36,1);
    ch37.to_shell.push(IpcMsg{kind:msg_kind::INTENT,generation:1,
        words:[10,0,0,0]});
    ch37.to_shell.push(IpcMsg{kind:msg_kind::INTENT,generation:1,
        words:[(1u64<<32)+1,0,0,0]});
    ch37.to_shell.push(IpcMsg{kind:msg_kind::INTENT,generation:1,
        words:[5,42,0,0]});
    assert_eq!(ch37.poll_intent(),Some((Intent::NetworkFetch,42))); checks+=1;
    assert!(!ch37.send_frame(0,600,0x4000)); checks+=1;
    // IOMMU phys overflow refused.
    let mut io36=Iommu::new();
    assert!(!io36.map_dma(1,1,0x1_0000,u64::MAX-0xFFF,2,true,1)); checks+=1;
    assert!(io36.map_dma(1,1,0x1_0000,0x80_0000,2,true,1)); checks+=1;
    // DMAR: include_all on second DRHD, HAW-1, trailing bytes.
    let mut b36=[0u8;80]; b36[0..4].copy_from_slice(b"DMAR");
    b36[4..8].copy_from_slice(&80u32.to_le_bytes()); b36[36]=39;
    b36[48..50].copy_from_slice(&0u16.to_le_bytes());
    b36[50..52].copy_from_slice(&16u16.to_le_bytes());
    b36[56..64].copy_from_slice(&0xFED9_0000u64.to_le_bytes());
    b36[64..66].copy_from_slice(&0u16.to_le_bytes());
    b36[66..68].copy_from_slice(&16u16.to_le_bytes()); b36[68]=1;
    b36[72..80].copy_from_slice(&0xFEDA_0000u64.to_le_bytes());
    let info36=parse_dmar(&b36).unwrap();
    assert!(info36.include_all&&info36.drhd_count==2
        &&info36.host_address_width==40
        &&info36.register_base==0xFED9_0000); checks+=1;
    let mut b37=b36; b37[4..8].copy_from_slice(&79u32.to_le_bytes());
    assert_eq!(parse_dmar(&b37),None); checks+=1;
    // Grants: expiry split both orders, revoke all entries.
    let mut g36=GrantSet::new();
    g36.grant(7,cap::CAMERA,1000,true);
    g36.grant(7,cap::NETWORK,0,false);
    assert_eq!(g36.caps_for(7,99_999),cap::NETWORK); checks+=1;
    assert!(!g36.grant(7,1<<31,0,true)); checks+=1;
    assert!(g36.revoke(7,cap::NETWORK|cap::CAMERA)); checks+=1;
    assert_eq!(g36.caps_for(7,0),0); checks+=1;
    assert!(!g36.revoke(7,cap::NETWORK)); checks+=1;
    // Backup checksum covers secret flag; executor terminal.
    let e36=[BackupEntry{path_hash:11,size:10,hash64:1,secret:false,category:0}];
    let e37=[BackupEntry{path_hash:11,size:10,hash64:1,secret:true,category:0}];
    assert_ne!(backup_manifest_checksum(&e36),
        backup_manifest_checksum(&e37)); checks+=1;
    let (mut ex36,_)=RestoreExecutor::start(&e36,
        backup_manifest_checksum(&e36),false).unwrap();
    assert_eq!(ex36.snapshot_done(),RestoreStep::Apply(0)); checks+=1;
    assert_eq!(ex36.snapshot_done(),RestoreStep::Apply(0)); checks+=1;
    assert_eq!(ex36.applied_file(false),RestoreStep::Rollback); checks+=1;
    assert_eq!(ex36.applied_file(true),RestoreStep::Rollback); checks+=1;
    assert_eq!(ex36.commit(),RestoreStep::Refused); checks+=1;
    // Status: object ids above 63 shown; UTF-8 truncation.
    let mut sh38=ShellIsolation::new();
    sh38.open(500,DomainKind::BrowserTab,0,cap::NONE,0);
    let mut dumps36=CrashDumpRing::new();
    dumps36.route_and_dump(&mut sh38,500,CrashCause::Panic,5);
    let mut lines36=[StatusLine::EMPTY;MAX_STATUS_LINES];
    let n36=render_isolation_status(&sh38,&dumps36,
        &CapabilityBroker::new(),&mut lines36);
    assert!(n36>=3&&lines36[2].as_str().contains("object=500")); checks+=1;
    let mut line36=StatusLine::EMPTY;
    use std::fmt::Write as _;
    let _=write!(line36,"{}", "é".repeat(50));
    assert_eq!(line36.as_str().chars().count(),36); checks+=1;
    // PML4 reserved bits; context FPD; certify bus binding.
    let mut kern36=[0u64;PML4_ENTRIES];
    kern36[256]=0x10_0000|pte::PRESENT|pte::WRITABLE;
    let mut user36=[0u64;KERNEL_HALF_START];
    user36[0]=0x20_0000|pte::PRESENT|pte::USER;
    let mut bad36=user36; bad36[0]|=1<<7;
    assert_eq!(build_domain_root(&kern36,&bad36),
        Err(RootError::BadEntryAddress)); checks+=1;
    let mut vroot36=VtdRootTable::new();
    vroot36.set_bus(0,0x40_0000).unwrap();
    let mut vctx36=VtdContextTable::new();
    vctx36.set_device(0x18,0x50_0000,VtdAddressWidth::Aw48,4).unwrap();
    let mut asg36=DriverDomainAssignments::new();
    asg36.assign(7,0x18,3,1); asg36.note_mapping(7,0x18);
    assert_eq!(certify_vtd_tables(0x3F_0000,&vroot36,&[vctx36],
        &asg36,false,false),Err(VtdTableError::DomainWithoutContext));
    checks+=1;
    let mut vfpd=vctx36; vfpd.entries[0x18*2]|=1<<1;
    assert_eq!(vfpd.validate(),Err(VtdTableError::ReservedBitsSet));
    checks+=1;
    // Tab runtime: duplicate root, reload-active focus, mask.
    let mut tr36=TabRuntime::new();
    assert!(tr36.register(1,0x10_0000,1)); checks+=1;
    assert!(!tr36.register(2,0x10_0000,1)); checks+=1;
    assert!(!tr36.register(2,0x10_0000_0000_0000,1)); checks+=1;
    tr36.focus(1,1);
    let gen36=tr36.reload(1,0x11_0000).unwrap();
    assert_eq!(desktop_tab_focus(&mut tr36,1,gen36),
        FocusOutcome::Switched(1)); checks+=1;
    assert_eq!(desktop_tab_focus(&mut tr36,1,gen36),
        FocusOutcome::AlreadyActive); checks+=1;
    // Inventory/windows/mappings: bridge, identity 0, DID
    // duplicate/zero/wrap, slot reuse, phys overflow, counts.
    assert!(!pci_is_dma_capable(0x06,0x00,0x4)); checks+=1;
    assert_eq!(identity_window_gib(0),0); checks+=1;
    assert_eq!(identity_window_gib(1),1); checks+=1;
    assert_eq!(identity_window_gib(u64::MAX),64); checks+=1;
    let mut inv36=DmaInventory::new();
    inv36.add(0,0xF8,0x01,0x06,0x4); inv36.add(0,0x10,0x02,0x00,0);
    inv36.count=u32::MAX;
    assert_eq!(inv36.buses_present(),1); checks+=1;
    inv36.count=2;
    let mut wt36=DmaWindowTable::new(0x1_0000_0000,1<<30);
    assert_eq!(wt36.allocate_all(&inv36,4,1),2); checks+=1;
    let dev36=inv36.get(0).unwrap();
    assert!(wt36.allocate(dev36,0,1).is_none()); checks+=1;
    assert!(wt36.revoke(4)); checks+=1;
    assert!(wt36.allocate(dev36,4,2).is_some()); checks+=1;
    assert_eq!(wt36.live_count(),2); checks+=1;
    let mut wt37=DmaWindowTable::new(0x1_0000_0000,1<<30);
    assert_eq!(wt37.allocate_all(&inv36,u16::MAX,1),0); checks+=1;
    let mut mt36=DmaMappingTable::new();
    assert_eq!(mt36.map(&wt36,5,0,1,true),None); checks+=1;
    assert_eq!(mt36.map(&wt36,5,u64::MAX-0xFFF,2,true),None); checks+=1;
    assert!(mt36.map(&wt36,5,0x80_0000,1,true).is_some()); checks+=1;
    mt36.count=u32::MAX;
    assert_eq!(mt36.live_count(),1); checks+=1;
    // Seeded-random invariants: spawn caps always subset of
    // parent and of cap::ALL; ring never exceeds slots.
    let mut seed36=0x1234_5678_9ABC_DEF0u64;
    let mut next36=move||{seed36^=seed36<<13;seed36^=seed36>>7;
        seed36^=seed36<<17;seed36};
    for _ in 0..2000 {
        let mut sr=Supervisor::new();
        let par=sr.spawn(DomainKind::App,-1,next36() as u32,0);
        let child=sr.spawn(DomainKind::App,par,next36() as u32,0);
        assert_eq!(sr.caps(child)&!sr.caps(par),0);
        assert_eq!(sr.caps(child)&!cap::ALL,0);
    }
    checks+=1;
    println!("app-isolation differential: {checks}/{checks} passed");
}
