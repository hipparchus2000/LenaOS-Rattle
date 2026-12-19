// Differential vectors for src/lib.rt, run as plain Rust (the
// Rattle contract clauses are stripped first). UNVERIFIED as
// Rattle: this proves the Rust-dialect logic matches the
// LenaOS source behaviour on these vectors, nothing more.
// Reproduce:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]' \
//     src/lib.rt > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff && /tmp/diff
// (tests/lib.rs is generated, not committed.)
#[path = "lib.rs"]
mod lib;
use lib::*;
use ListenMode::*;

fn ind(s: &ListenState) -> String {
    let mut buf = [0u8; 32];
    let n = s.indicator_text(&mut buf);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // Boot defaults: nothing listens.
    let mut s = ListenState::new();
    check("default-off", s.mode == Off && !s.wake_armed && !s.consent && !s.gguf_autoload);
    check("default-phrase", s.wake_phrase() == b"Computer");
    check("default-indicator", ind(&s) == "Mic off");
    // Q1: explicit allowed in Off, background refused + counted.
    check("explicit-in-off", s.capture_allowed(true).is_ok());
    check("background-in-off-refused", s.capture_allowed(false).is_err() && s.captures_refused == 1);

    // Cycle Off->PTT->Wake->Off, arming sync, consent once.
    check("cycle-ptt", s.cycle_listen_mode() == PushToTalk && s.consent && !s.wake_armed);
    check("ptt-indicator", ind(&s) == "Push to talk (F9)");
    check("cycle-wake", s.cycle_listen_mode() == WakeWord && s.wake_armed);
    check("wake-indicator", ind(&s) == "Say \"Computer\"");
    check("background-in-wake", s.capture_allowed(false).is_ok());
    check("cycle-off", s.cycle_listen_mode() == Off && !s.wake_armed);

    // Mute wins over explicit, background, and mode requests.
    s.set_listen_mode(WakeWord).unwrap();
    s.set_mic_muted(true);
    check("q2-mode-survives-mute", s.mode == WakeWord && s.wake_armed);
    check("muted-indicator", ind(&s) == "MIC MUTED");
    check("mute-beats-explicit", s.capture_allowed(true).is_err());
    check("mute-beats-background", s.capture_allowed(false).is_err());
    check("mute-refuses-ptt", s.set_listen_mode(PushToTalk).is_err() && s.mode == WakeWord);
    check("mute-allows-off", s.set_listen_mode(Off).is_ok());
    check("cycle-muted-lands-off", s.cycle_listen_mode() == Off && s.mode == Off);
    // Q5: refused arm clears armed flag.
    s.load_setting(b"listen_mode", b"wake-word");
    s.load_setting(b"wake_armed", b"on");
    s.set_wake_armed(true); // muted -> refused
    check("q5-refused-arm-clears", s.mode == WakeWord && !s.wake_armed);
    s.set_mic_muted(false);
    check("desync-fails-closed", s.capture_allowed(false).is_err());
    s.set_listen_mode(WakeWord).unwrap();
    check("resync-arms", s.wake_armed && s.capture_allowed(false).is_ok());

    // Capture accounting + indicator priority (Q2 mid-capture mute).
    s.begin_capture(false).unwrap();
    check("listening-now", ind(&s) == "LISTENING NOW" && s.captures_started == 1);
    s.set_mic_muted(true);
    check("q2-muted-mid-capture", ind(&s) == "MIC MUTED" && s.capture_active);
    s.note_capture_stop();
    s.set_mic_muted(false);
    check("after-stop-wake-label", ind(&s) == "Say \"Computer\"");
    let refused_before = s.captures_refused;
    s.set_mic_muted(true);
    check("begin-refused-no-start", s.begin_capture(true).is_err() && !s.capture_active
        && s.captures_refused == refused_before + 1);
    s.set_mic_muted(false);

    // Wake-armed surface: disarm in PTT leaves mode; in Wake -> Off.
    s.set_listen_mode(PushToTalk).unwrap();
    s.set_wake_armed(false);
    check("disarm-ptt-keeps-mode", s.mode == PushToTalk);
    s.set_wake_armed(true);
    check("arm-sets-wake", s.mode == WakeWord && s.wake_armed);
    s.set_wake_armed(false);
    check("disarm-wake-off", s.mode == Off && !s.wake_armed);

    // Phrase validation: filter, trim, bounds.
    check("phrase-ok", s.set_wake_phrase(b"  Hey Lena! ").is_ok() && s.wake_phrase() == b"Hey Lena");
    check("phrase-too-short", s.set_wake_phrase(b"ab").is_err() && s.wake_phrase() == b"Hey Lena");
    check("phrase-punct-only", s.set_wake_phrase(b"!!!").is_err());
    check("phrase-24-plus-trailing", s.set_wake_phrase(b"abcdefghijklmnopqrstuvwx    !!!").is_ok()
        && s.wake_phrase().len() == 24);
    check("phrase-25-refused", s.set_wake_phrase(b"abcdefghijklmnopqrstuvwxy").is_err());
    check("phrase-interior-spaces", s.set_wake_phrase(b"a  b c").is_ok() && s.wake_phrase() == b"a  b c");
    s.set_wake_phrase(b"Computer").unwrap();

    // Poll decision + backoff + threshold.
    s.set_listen_mode(WakeWord).unwrap();
    check("poll-capture", s.poll_decision(1000, 1000) == PollDecision::CaptureWindow(1600));
    check("poll-too-soon", s.poll_decision(999, 1000) == PollDecision::TooSoon);
    s.set_mic_muted(true);
    check("poll-muted", s.poll_decision(2000, 1000) == PollDecision::Muted);
    s.set_mic_muted(false);
    s.set_listen_mode(Off).unwrap();
    check("poll-not-wake", s.poll_decision(2000, 1000) == PollDecision::NotWakeMode);
    check("backoff", ListenState::next_poll_after_window(5000) == 5100
        && ListenState::next_poll_after_error(5000) == 35000);
    check("threshold", ListenState::is_detection(849) && !ListenState::is_detection(850)
        && ListenState::is_detection(379) && !ListenState::is_detection(1028));
    s.note_wake_window(true, false);
    s.note_wake_window(false, true);
    check("wake-counters", (s.wake_windows, s.wake_detections, s.wake_errors) == (2, 1, 1));

    // GGUF autoload plan.
    let mut g = ListenState::new();
    let p = g.autoload_plan(true, true, true, true, true);
    check("autoload-off-mode", p.load_llm && !p.load_whisper && !p.load_piper);
    g.set_listen_mode(WakeWord).unwrap();
    let p = g.autoload_plan(true, false, true, true, false);
    check("autoload-listening", !p.load_llm && p.load_whisper && !p.load_piper);
    let p = g.autoload_plan(true, true, false, true, true);
    check("autoload-piper", p.load_llm && !p.load_whisper && p.load_piper);
    check("autoload-flip", g.set_gguf_autoload(true) && !g.set_gguf_autoload(false));

    // Idle unload: exempt autoload, never-used, timing, Q4, once-only.
    let mut g = ListenState::new();
    check("idle-never-used", g.idle_unload_poll(10_000_000, false).is_none());
    g.note_voice_use(1000);
    check("idle-not-yet", g.idle_unload_poll(1000 + 299_999, false).is_none());
    g.set_gguf_autoload(true);
    check("idle-autoload-exempt", g.idle_unload_poll(1000 + 300_000, false).is_none());
    g.set_gguf_autoload(false);
    g.set_listen_mode(WakeWord).unwrap();
    let plan = g.idle_unload_poll(1000 + 300_000, true).unwrap();
    check("q4-idle-evicts-whisper-in-wake", plan.evict_whisper && !plan.evict_piper && plan.evict_llm_session);
    check("idle-fires-once", g.idle_unload_poll(1000 + 600_000, true).is_none());
    g.set_idle_unload_min(0);
    check("idle-clamp-lo", g.idle_unload_min == 1);
    g.set_idle_unload_min(9999);
    check("idle-clamp-hi", g.idle_unload_min == 120);

    // Settings round-trip + Q3 restore quirks.
    let mut a = ListenState::new();
    a.set_listen_mode(WakeWord).unwrap();
    a.set_wake_phrase(b"Hey Lena").unwrap();
    a.set_gguf_autoload(true);
    a.set_idle_unload_min(15);
    let mut buf = [0u8; 256];
    let n = a.settings_lines(&mut buf).unwrap();
    let text = String::from_utf8_lossy(&buf[..n]).into_owned();
    check("settings-format", text == "mic_muted=off\nwake_armed=on\nlisten_mode=wake-word\n\
        wake_phrase=Hey Lena\nlisten_consent=on\ngguf_autoload=on\nidle_unload_min=15\n");
    let mut b = ListenState::new();
    for line in text.lines() {
        let (k, v) = line.split_once('=').unwrap();
        assert!(b.load_setting(k.as_bytes(), v.as_bytes()));
    }
    check("settings-roundtrip", b.mode == WakeWord && b.wake_armed && b.consent
        && b.gguf_autoload && b.idle_unload_min == 15 && b.wake_phrase() == b"Hey Lena");
    // Q3: muted+wake restored from file; gate still refuses.
    let mut c = ListenState::new();
    c.load_setting(b"mic_muted", b"on");
    c.load_setting(b"wake_armed", b"on");
    c.load_setting(b"listen_mode", b"wake-word");
    check("q3-restore-muted-wake", c.mic_muted && c.mode == WakeWord
        && c.capture_allowed(false).is_err() && ind(&c) == "MIC MUTED");
    // mic_muted=off in file does not unmute (loader only acts on "on").
    c.load_setting(b"mic_muted", b"off");
    check("q3-off-line-noop", c.mic_muted);
    // Phrase restore unfiltered; unknown mode -> Off; unknown key -> false.
    let mut d = ListenState::new();
    d.load_setting(b"wake_phrase", b"Hi!42");
    check("q3-phrase-unfiltered", d.wake_phrase() == b"Hi!42");
    d.load_setting(b"listen_mode", b"banana");
    check("unknown-mode-off", d.mode == Off);
    check("unknown-key", !d.load_setting(b"sticky_keys", b"on"));
    check("from-u32", ListenMode::from_u32(1) == PushToTalk
        && ListenMode::from_u32(2) == WakeWord && ListenMode::from_u32(99) == Off);

    println!("\n{pass} checks passed");
}
