use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use crate::folder::{Answer, Carried, FolderKeys, Unanswered, Word};
use crate::MeshCopy;

/// The id and key two boxes must agree on, so a change here splits a mesh.
#[test]
fn a_line_is_the_command_the_folder_and_the_words() {
    let line = FolderKeys::named("abc", "abc").line("write", &["alpha/swarm", "6869"]);
    let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let id = &sha[..32];
    assert_eq!(line, format!("write\t{id}\t{sha}\talpha/swarm\t6869\n"));
    let share = FolderKeys::named("abc", "abc").line("share", &[]);
    assert_eq!(share, format!("share\t{id}\t{sha}\n"));
}

#[test]
fn an_answer_is_read_by_its_first_word() {
    let read = |reply: &str| Answer::read("read", reply);
    assert_eq!(read("ok\t6869\n"), Ok(Answer::Done("6869".to_string())));
    assert_eq!(read("ok\n"), Ok(Answer::Done(String::new())));
    assert_eq!(read("error\tthe object is not here\n"), Ok(Answer::Missing));
    let refused = read("error\tno such folder\n").unwrap_err();
    assert_eq!(
        refused.to_string(),
        "hivemind refused `read`: no such folder"
    );
    assert!(matches!(read(""), Err(Unanswered::Garbled { .. })));
}

#[test]
fn names_and_files_survive_the_trip() {
    assert_eq!(Answer::names("alpha,,beta"), ["alpha", "beta"]);
    assert_eq!(Answer::names("").len(), 0);
    assert_eq!(Carried::pack(b"hi"), "6869");
    assert_eq!(Carried::unpack("6869").as_deref(), Some(&b"hi"[..]));
    assert_eq!(Carried::unpack("686"), None);
    assert_eq!(Carried::unpack("zz"), None);
}

#[test]
fn a_copys_sha_covers_its_text_and_its_seal() {
    let copy = |text: &str, seal: Option<&str>| {
        MeshCopy::build()
            .box_name("alpha".to_string())
            .text(text.to_string())
            .seal(seal.map(str::to_string))
            .done()
    };
    assert_eq!(copy("a", None).sha(), copy("a", Some("")).sha());
    assert_ne!(copy("a", Some("b")).sha(), copy("ab", None).sha());
}

#[test]
fn a_topic_is_the_folders_id_without_its_key() {
    let keys = FolderKeys::named("a", "b");
    let line = keys.topic_line("say", &["beef"]);
    let words: Vec<&str> = line.trim_end().split('\t').collect();
    assert_eq!((words[0], words[1].len(), words[2]), ("say", 32, "beef"));
}

#[test]
fn a_word_keeps_its_box_and_drops_what_is_no_text() {
    let heard = "a.local\t6f6b\tb.local\tff\tc.local\tzz\td.local";
    assert_eq!(Word::all(heard), [Word::new("a.local".into(), "ok".into())]);
    assert_eq!(Word::all(""), []);
}
