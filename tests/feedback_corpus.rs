// Synthetic evaluation; no corpus derived from member chat.
use msr_discord_prototype::feedback::{classify, Kind, Label, Topic};
use Kind::{Bug, Review, Suggestion};
use Topic::*;

#[test]
fn multilingual_synthetic_evaluation() {
    let examples: &[(&str, Kind, Topic)] = &[
        ("feedback: After respawning the moped won't turn left.",Bug,LeftAfterRespawn),
        ("bug: lepas spawn motor langsung tak boleh belok kiri",Bug,LeftAfterRespawn),
        ("masukan: habis respawn tombol belok kiri nggak berfungsi",Bug,LeftAfterRespawn),
        ("BUG: can’t steer right after respawn",Bug,RightAfterRespawn),
        ("lapor bug: motor tak dapat belok kanan selepas respawn",Bug,RightAfterRespawn),
        ("feedback: habis respawn motor tidak bisa belok kanan",Bug,RightAfterRespawn),
        ("bug: handling feels broken in corners",Bug,Steering),
        ("laporan bug: motor susah membelok kiri",Bug,Steering),
        ("bug: tombol belok kanan tidak berfungsi",Bug,Steering),
        ("feedback: the frame rate drops, fps is unplayable",Bug,Performance),
        ("bug: FPS jatuh bila masuk game",Bug,Performance),
        ("masukan: fps turun terus, game ngelag",Bug,Performance),
        ("bug: game crashes when I respawn",Bug,CrashDisconnect),
        ("feedback: saya terkeluar daripada game",Bug,CrashDisconnect),
        ("bug: game tiba tiba keluar sendiri",Bug,CrashDisconnect),
        ("bug: stuck at spawn",Bug,Spawn),
        ("lapor bug: motor tak muncul selepas respawn",Bug,Spawn),
        ("bug: spawn gagal",Bug,Spawn),
        ("feedback: I lost all my saved progress",Bug,ProgressLoss),
        ("bug: simpanan garaj hilang",Bug,ProgressLoss),
        ("bug: data inventori hilang",Bug,ProgressLoss),
        ("bug: rewards did not appear",Bug,Economy),
        ("feedback: duit hilang selepas balapan",Bug,Economy),
        ("bug: hadiah hilang",Bug,Economy),
        ("bug: mobile controls are unresponsive",Bug,Controls),
        ("feedback: butang tak respon",Bug,Controls),
        ("bug: tombol tidak berfungsi",Bug,Controls),
        ("bug: bike engine is broken",Bug,Bikes),
        ("lapor bug: enjin motosikal rosak",Bug,Bikes),
        ("bug: mesin motor gagal",Bug,Bikes),
        ("bug: stuck on map",Bug,Map),
        ("lapor bug: jalan raya rosak",Bug,Map),
        ("bug: peta tidak muncul",Bug,Map),
        ("bug: matchmaking failed",Bug,Multiplayer),
        ("feedback: tak boleh masuk server",Bug,Multiplayer),
        ("bug: lobby gagal",Bug,Multiplayer),
        ("feedback: Please let me move my touch buttons.",Suggestion,Controls),
        ("cadangan: boleh tambah kawalan yang boleh ubah",Suggestion,Controls),
        ("saran: pengen tombol yang bisa dipindah",Suggestion,Controls),
        ("suggestion: can we get neon paint for bikes",Suggestion,Bikes),
        ("cadangan: tambah warna motor",Suggestion,Bikes),
        ("masukan: ingin skin motor",Suggestion,Bikes),
        ("feedback: could you add a new circuit",Suggestion,Map),
        ("cadangan: tambah litar bukit",Suggestion,Map),
        ("usulan: tambahkan peta baru",Suggestion,Map),
        ("suggestion: higher race rewards",Suggestion,Economy),
        ("cadangan: tambah ganjaran",Suggestion,Economy),
        ("saran: tambahkan hadiah",Suggestion,Economy),
        ("suggestion: private multiplayer lobby",Suggestion,Multiplayer),
        ("cadangan: tambah lobby",Suggestion,Multiplayer),
        ("saran: pengen matchmaking",Suggestion,Multiplayer),
        ("feedback: controller is amazing",Review,Unclear),
        ("feedback: dah okay, boleh belok kiri lepas respawn",Review,Unclear),
        ("bug: sudah normal, motor bisa belok",Review,Unclear),
        ("feedback: add more bikes and maps",Review,Unclear),
        ("feedback: crashes and FPS drop",Review,Unclear),
        ("bug: can't turn left or right after respawn",Review,Unclear),
        ("feedback: not sure what happened",Review,Unclear),
        ("bug: no lag now",Review,Unclear),
        ("suggestion: don't add maps",Review,Unclear),
        ("feedback: add bikes because controls are broken",Review,Unclear),
        ("bug: something weird happened",Review,Unclear),
        ("feedback: maybe the server broke",Review,Unclear),
    ];
    let mut failures=Vec::new();
    for (message,kind,topic) in examples {
        if classify(message)!=Some(Label{kind:*kind,topic:*topic}){
            failures.push(format!("{message:?}: {:?} != {:?}/{:?}",classify(message),kind,topic));
        }
    }
    println!("synthetic_corpus cases={} passed={} failed={}",examples.len(),examples.len()-failures.len(),failures.len());
    assert!(failures.is_empty(),"{}",failures.join("\n"));
}

#[test]
fn reject_unmarked_and_empty_and_bad_prefixes() {
    for x in ["", "hello", "motor tak boleh belok kiri", "private discussion: I lost my save",
        "MSR-TEST: Left turn stops working after I respawn.", "bug:", "someone else's bug: crash", "https://example.invalid/bug: fps", "feedback: !!!"] {
        assert!(classify(x).is_none(), "{x:?}");
    }
}
