// Differential vectors for src/lib.rt. Round 27 proved.
// Sequential main: global state shared, order matters.
// Strip (ensures/unconfined/Drop/targets out, std Mutex
// lock().unwrap() except the music STATE spin Mutex):
//   python3 - src/lib.rt tests/lib.rs <<'PY'
//   import re,sys
//   out=['pub mod bundle2_music {']; host=False
//   for l in open(sys.argv[1]).read().splitlines():
//       if 'pub mod host' in l: host=True
//       if re.match(r'\s*(ensures|requires) \{',l): continue
//       if re.match(r'\s*#\[(total|unconfined)\]',l): continue
//       if l.startswith('//!') or l.startswith('#![targets'): continue
//       l=l.replace(', Drop)',')').replace('#[derive(Drop)]','')
//       l=l.replace('.lock()','.lock().unwrap()')
//       if not host: l=l.replace('STATE.lock().unwrap()','STATE.lock()')
//       out.append(l)
//   out.append('}'); open(sys.argv[2],'w').write('\n'.join(out)+'\n')
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-music && timeout 60 /tmp/diff-bundle2-music
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_music;
use lib::bundle2_music::host;
use lib::bundle2_music::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::drivers::audio::reset(); host::ai::whisper::reset();
    fn frame(id:&str,text:&str)->Vec<u8>{let mut body=vec![3u8];body.extend_from_slice(text.as_bytes());let mut out=Vec::new();out.extend_from_slice(id.as_bytes());out.extend_from_slice(&(body.len() as u32).to_be_bytes());out.extend_from_slice(&[0,0]);out.extend_from_slice(&body);out}
    let mut frames=Vec::new();
    frames.extend(frame("TIT2","Blue Sky"));frames.extend(frame("TPE1","The Testers"));frames.extend(frame("TALB","Fixtures"));frames.extend(frame("TRCK","3/9"));
    let mut id3=Vec::new();id3.extend_from_slice(b"ID3");id3.extend_from_slice(&[3,0,0]);
    let size=frames.len();id3.extend_from_slice(&[((size>>21)&0x7F) as u8,((size>>14)&0x7F) as u8,((size>>7)&0x7F) as u8,(size&0x7F) as u8]);id3.extend_from_slice(&frames);
    check!("id3 parse", parse_id3(&id3)==("Blue Sky".into(),"The Testers".into(),"Fixtures".into(),3));
    check!("id3 not id3", parse_id3(b"hello world!")==("".into(),"".into(),"".into(),0));
    check!("id3 short", parse_id3(b"ID3")==("".into(),"".into(),"".into(),0));
    check!("m3u parse", parse_m3u("#EXTM3U\n/MUSIC/A.MP3\n\n  /MUSIC/B.MP3 \n# comment\n")==vec!["/MUSIC/A.MP3".to_string(),"/MUSIC/B.MP3".to_string()]);
    check!("match exact", match_score("the testers","The Testers")==1000);
    check!("match substring", match_score("blue sky","Blue Sky (live)")>=800);
    check!("match one letter finding", match_score("a","Blue Sky Band")==850);
    check!("match empty", match_score("","x")==0 && match_score("x","")==0);
    check!("match unrelated low", match_score("zzzz","Blue Sky")<400);
    check!("voice artist", parse_voice("play artist The Testers")==VoiceCommand::PlayArtist("The Testers".into()));
    check!("voice album/song/playlist", parse_voice("play album Fixtures")==VoiceCommand::PlayAlbum("Fixtures".into()) && parse_voice("play song Blue Sky")==VoiceCommand::PlaySong("Blue Sky".into()) && parse_voice("play playlist Favourites")==VoiceCommand::PlayPlaylist("Favourites".into()));
    check!("voice by", parse_voice("play Blue Sky by The Testers")==VoiceCommand::PlaySongBy("Blue Sky".into(),"The Testers".into()));
    check!("voice any", parse_voice("play East Pointers")==VoiceCommand::PlayAny("East Pointers".into()));
    check!("voice transport", parse_voice("next")==VoiceCommand::Next && parse_voice("skip.")==VoiceCommand::Next && parse_voice("previous")==VoiceCommand::Previous && parse_voice("pause")==VoiceCommand::Stop);
    check!("voice shuffle", parse_voice("shuffle on")==VoiceCommand::Shuffle(true) && parse_voice("shuffle")==VoiceCommand::Shuffle(true) && parse_voice("shuffle off")==VoiceCommand::Shuffle(false));
    check!("voice put on", parse_voice("put on Gordon")==VoiceCommand::PlayAny("Gordon".into()));
    check!("voice bare play finding", parse_voice("play")==VoiceCommand::PlayAny("play".into()));
    check!("voice empty unknown", matches!(parse_voice(""),VoiceCommand::Unknown(_)));
    // scan + play through stub fs/audio
    host::fs::boot_disk::seed("/MUSIC/Blue Sky.MP3",&id3);
    host::fs::boot_disk::seed("/MUSIC/plain.mp3",b"not mp3 data at all");
    host::fs::boot_disk::seed("/MUSIC/my.list.m3u",b"/MUSIC/Blue Sky.MP3\n");
    check!("scan counts", scan()==(2,1));
    host::drivers::audio::mp3::set_decoded(Ok((vec![100i16,-100,200,-200],44100,2)));
    check!("play mp3 stereo downmix", play_mp3_file("/MUSIC/Blue Sky.MP3",0) && host::drivers::audio::played()==vec![(2,44100)]);
    check!("play mp3 offset skip", play_mp3_file("/MUSIC/Blue Sky.MP3",1000) && host::drivers::audio::played().last()==Some(&(0,44100)));
    check!("play missing false", !play_mp3_file("/MUSIC/nope.mp3",0));
    host::drivers::audio::mp3::set_decoded(Err("bad".into()));
    check!("play decode fail false", !play_mp3_file("/MUSIC/Blue Sky.MP3",0));
    execute(VoiceCommand::Shuffle(true));
    execute(VoiceCommand::Next);
    execute(VoiceCommand::Stop);
    execute(VoiceCommand::Unknown("blah".into()));
    handle_command("list");
    handle_command("queue");
    host::ai::whisper::set_text(Some("next".into()));
    handle_command("voice model.gguf record");
    check!("voice whisper edge", host::ai::whisper::calls().len()==1);
    handle_command("bogus words here");


    // ---- round 27: Jeff boundary method ----
    // match_score edit_distance cutoff 64: 63/64/65, above, type-ish extremes
    for n in [0usize,1,63,64,65,66,100,1000] {
        check!("match long unrelated bounded", match_score(&"a".repeat(n),&"b".repeat(n))<=1000);
    }
    check!("match 65 unrelated zero (MAX/2 dist, was overflow)", match_score(&"a".repeat(65),&"b".repeat(65))==0);
    check!("match 100 unrelated zero", match_score(&"a".repeat(100),&"b".repeat(100))==0);
    check!("match long exact", match_score(&"word ".repeat(30),&"word ".repeat(30))==1000);
    check!("match long containment", match_score(&"a".repeat(100),&format!("{}b","a".repeat(100)))==850);
    check!("match edit boundary 525", match_score("abcd","abce")==525);
    check!("match edit boundary 467", match_score("abc","abd")==467);
    check!("match punct only zero", match_score("!!!","???")==0);
    check!("match unicode exact", match_score("İbrahim","İbrahim")==1000);
    // seeded random: 3 in-range lengths, 2 above cutoff, 2 below (empty/tiny)
    let mut rng: u64 = 0x1234_5678_9abc_def0;
    let mut next = move || { rng ^= rng<<13; rng ^= rng>>7; rng ^= rng<<17; rng };
    for (lo,hi) in [(1usize,64usize),(1,64),(1,64),(65,300),(65,300),(0,1),(0,1)] {
        let n = lo + (next() % ((hi-lo+1) as u64)) as usize;
        let q: String = (0..n).map(|_| (b'a'+(next()%26) as u8) as char).collect();
        let v: String = (0..n).map(|_| (b'a'+(next()%26) as u8) as char).collect();
        check!("match seeded random bounded", match_score(&q,&v)<=1000);
    }
    // parse_id3 boundaries
    fn id3wrap(major:u8,flags:u8,frames:&[u8])->Vec<u8>{let mut out=Vec::new();out.extend_from_slice(b"ID3");out.extend_from_slice(&[major,0,flags]);let size=frames.len();out.extend_from_slice(&[((size>>21)&0x7F) as u8,((size>>14)&0x7F) as u8,((size>>7)&0x7F) as u8,(size&0x7F) as u8]);out.extend_from_slice(frames);out}
    check!("id3 track u32 max", parse_id3(&id3wrap(3,0,&frame("TRCK","4294967295"))).3==u32::MAX);
    check!("id3 track u32 max+1 zero", parse_id3(&id3wrap(3,0,&frame("TRCK","4294967296"))).3==0);
    check!("id3 track zero/space", parse_id3(&id3wrap(3,0,&frame("TRCK"," 0 /9"))).3==0 && parse_id3(&id3wrap(3,0,&frame("TRCK"," 7 /9"))).3==7);
    // v2.2 3-char ids, 3-byte size
    let mut f22=Vec::new(); f22.extend_from_slice(b"TT2"); f22.extend_from_slice(&[0,0,6]); f22.extend_from_slice(&[3]); f22.extend_from_slice(b"Hello");
    check!("id3 v22 title", parse_id3(&id3wrap(2,0,&f22)).0=="Hello");
    // v2.4 syncsafe frame size
    let mut f24=Vec::new(); f24.extend_from_slice(b"TIT2"); f24.extend_from_slice(&[0,0,0,6]); f24.extend_from_slice(&[0,0]); f24.extend_from_slice(&[3]); f24.extend_from_slice(b"World");
    check!("id3 v24 title", parse_id3(&id3wrap(4,0,&f24)).0=="World");
    // extended header: huge ext skips past end, no panic; small ext lands on frame
    let mut ext_huge=Vec::new(); ext_huge.extend_from_slice(&u32::MAX.to_be_bytes()); ext_huge.extend_from_slice(&frame("TIT2","Nope"));
    check!("id3 ext huge empty", parse_id3(&id3wrap(3,0x40,&ext_huge)).0=="");
    let mut ext_small=Vec::new(); ext_small.extend_from_slice(&0u32.to_be_bytes()); ext_small.extend_from_slice(&frame("TIT2","After Ext"));
    check!("id3 ext zero title", parse_id3(&id3wrap(3,0x40,&ext_small)).0=="After Ext");
    // truncated frame: declared size u32::MAX, body clamped to tag end
    let mut trunc=Vec::new(); trunc.extend_from_slice(b"TIT2"); trunc.extend_from_slice(&u32::MAX.to_be_bytes()); trunc.extend_from_slice(&[0,0]); trunc.extend_from_slice(&[3]); trunc.extend_from_slice(b"Clamped");
    check!("id3 truncated frame clamped", parse_id3(&id3wrap(3,0,&trunc)).0=="Clamped");
    // zero-size frame breaks; duplicate overwrites (pinned)
    let mut dup=frame("TIT2","First"); dup.extend(frame("TIT2","Second"));
    check!("id3 duplicate overwrites", parse_id3(&id3wrap(3,0,&dup)).0=="Second");
    // UTF-16 LE/BE BOM, enc2 BE, odd trailing byte
    fn frame_raw(id:&str,body:&[u8])->Vec<u8>{let mut out=Vec::new();out.extend_from_slice(id.as_bytes());out.extend_from_slice(&(body.len() as u32).to_be_bytes());out.extend_from_slice(&[0,0]);out.extend_from_slice(body);out}
    check!("id3 utf16le bom", parse_id3(&id3wrap(3,0,&frame_raw("TIT2",&[1,0xFF,0xFE,b'H',0,b'i',0]))).0=="Hi");
    check!("id3 utf16be bom", parse_id3(&id3wrap(3,0,&frame_raw("TIT2",&[1,0xFE,0xFF,0,b'H',0,b'i']))).0=="Hi");
    check!("id3 utf16be enc2 odd", parse_id3(&id3wrap(3,0,&frame_raw("TIT2",&[2,0,b'H',0,b'i',0xAB]))).0=="Hi");
    check!("id3 enc only empty", parse_id3(&id3wrap(3,0,&frame_raw("TIT2",&[3]))).0=="");
    check!("id3 exact 10 bytes empty", parse_id3(&id3wrap(3,0,&[]))==("".into(),"".into(),"".into(),0));
    check!("id3 9 bytes empty", parse_id3(b"ID3\x03\0\0\0\0\0").0=="");
    // parse_voice boundaries / non-ASCII (to_ascii_lowercase preserves bytes)
    check!("voice nonascii artist", parse_voice("play artist İSTANBUL ĞÜŞİÖÇ")==VoiceCommand::PlayArtist("İSTANBUL ĞÜŞİÖÇ".into()));
    check!("voice nonascii by", parse_voice("play Şarkı by İbrahim")==VoiceCommand::PlaySongBy("Şarkı".into(),"İbrahim".into()));
    check!("voice upper prefix casing kept", parse_voice("PLAY ARTIST The Testers")==VoiceCommand::PlayArtist("The Testers".into()));
    check!("voice track prefix", parse_voice("play track Blue Sky")==VoiceCommand::PlaySong("Blue Sky".into()));
    check!("voice put on album", parse_voice("put on album Fixtures")==VoiceCommand::PlayAlbum("Fixtures".into()));
    check!("voice by alone any", parse_voice("play by x")==VoiceCommand::PlayAny("by x".into()));
    check!("voice trailing by any", parse_voice("play x by")==VoiceCommand::PlayAny("x by".into()));
    check!("voice spaces unknown/any", matches!(parse_voice("   "),VoiceCommand::Unknown(_)));
    // parse_m3u boundaries
    check!("m3u empty/comments", parse_m3u("").is_empty() && parse_m3u("#a\n#b\n").is_empty());
    check!("m3u crlf", parse_m3u("/a.mp3\r\n/b.mp3\r\n")==vec!["/a.mp3".to_string(),"/b.mp3".to_string()]);
    // play_mp3_file channel/offset boundaries (rate 1000, 1000 mono samples)
    host::fs::boot_disk::seed("/MUSIC/x.mp3",b"x");
    host::drivers::audio::mp3::set_decoded(Ok(((0..1000).map(|i| i as i16).collect(),1000,1)));
    for (off,left) in [(0u32,1000usize),(1,999),(999,1),(1000,0),(1001,0),(u32::MAX,0)] {
        check!("play offset boundary", play_mp3_file("/MUSIC/x.mp3",off) && host::drivers::audio::played().last()==Some(&(left,1000)));
    }
    host::drivers::audio::mp3::set_decoded(Ok((vec![i16::MAX,i16::MAX,i16::MIN,i16::MIN,7],44100,2)));
    check!("play stereo extremes odd", play_mp3_file("/MUSIC/x.mp3",0) && host::drivers::audio::played().last()==Some(&(2,44100)));
    host::drivers::audio::mp3::set_decoded(Ok((vec![1,2,3,4,5,6],44100,3)));
    check!("play 3ch downmix pairs", play_mp3_file("/MUSIC/x.mp3",0) && host::drivers::audio::played().last()==Some(&(3,44100)));
    host::drivers::audio::mp3::set_decoded(Ok((vec![1,2,3],0,0)));
    check!("play 0ch 0rate max offset", play_mp3_file("/MUSIC/x.mp3",u32::MAX) && host::drivers::audio::played().last()==Some(&(3,0)));
    host::drivers::audio::mp3::set_decoded(Ok((vec![1,2,3],u32::MAX,1)));
    check!("play max rate max offset", play_mp3_file("/MUSIC/x.mp3",u32::MAX) && host::drivers::audio::played().last()==Some(&(0,u32::MAX)));
    // execute paths against scanned library (2 tracks, 1 playlist from above)
    host::drivers::audio::mp3::set_decoded(Ok((vec![100i16,-100,200,-200],44100,2)));
    let before=host::drivers::audio::played().len();
    execute(VoiceCommand::Shuffle(false));
    execute(VoiceCommand::PlayArtist("The Testers".into()));
    check!("execute artist plays 1", host::drivers::audio::played().len()==before+1);
    execute(VoiceCommand::PlayPlaylist("list".into()));
    check!("execute playlist plays 1", host::drivers::audio::played().len()==before+2);
    execute(VoiceCommand::PlayAny("zzzzqqqq".into()));
    check!("execute any no match plays 0", host::drivers::audio::played().len()==before+2);
    execute(VoiceCommand::Next);
    execute(VoiceCommand::Previous);
    check!("execute next/prev at ends plays 0", host::drivers::audio::played().len()==before+2);
    handle_command("status");
    handle_command("shuffle off");
    handle_command("voice onlyone");
    // scan depth + cap boundaries (fresh fs; last, state replaced)
    host::fs::boot_disk::reset();
    host::fs::boot_disk::seed("/MUSIC/a/b/c/shallow.mp3",b"x");
    host::fs::boot_disk::seed("/MUSIC/a/b/c/d/deep.mp3",b"x");
    check!("scan depth 3 boundary", scan()==(1,0));
    host::fs::boot_disk::reset();
    for i in 0..2001 { host::fs::boot_disk::seed(&format!("/MUSIC/t{:04}.mp3",i),b"x"); }
    check!("scan cap 2000 of 2001", scan()==(2000,0));

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
