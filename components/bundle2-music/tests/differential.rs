// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_music {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-music && timeout 60 /tmp/diff-bundle2-music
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

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
