//! The environment runner against a real machine.

use std::path::Path;

use losos_t3_core::{EnvAnswer, EnvAsk, FilePath};

use super::EnvRunner;
use crate::home::Home;

struct Test;

impl Test {
    fn home(name: &str) -> Home {
        let folder_name = format!("losos-t3-env-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder_name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Home::new(FilePath::new(folder.display().to_string()).unwrap())
    }

    fn path(home: &Home, inside: &str) -> String {
        format!("{}/{inside}", home.at().display())
    }

    async fn ask(home: &Home, ask: &EnvAsk) -> EnvAnswer {
        EnvRunner::run(ask, home).await
    }
}

#[tokio::test]
async fn exec_runs_in_a_shell_and_with_arguments() {
    let home = Test::home("exec");
    let shell = EnvAsk::Exec {
        command: "printf shell".into(),
        args: None,
        cwd: None,
        timeout_secs: Some(5),
    };
    let answer = Test::ask(&home, &shell).await;
    let EnvAnswer::Exec {
        exit_code,
        signal,
        stdout,
        stderr,
        timed_out,
        truncated,
    } = answer
    else {
        std::panic!("not an exec answer");
    };
    assert_eq!(
        (exit_code, signal, stdout.as_str(), stderr.as_str()),
        (Some(0), None, "shell", "")
    );
    assert!(!timed_out && !truncated);
    let direct = EnvAsk::Exec {
        command: "printf".into(),
        args: Some(Vec::from(["%s".into(), "args".into()])),
        cwd: None,
        timeout_secs: Some(5),
    };
    let answer = Test::ask(&home, &direct).await;
    let EnvAnswer::Exec {
        stdout, exit_code, ..
    } = answer
    else {
        std::panic!("not an exec answer");
    };
    assert_eq!((stdout.as_str(), exit_code), ("args", Some(0)));
}

#[tokio::test]
async fn exec_stops_at_the_timeout() {
    let home = Test::home("timeout");
    let ask = EnvAsk::Exec {
        command: "printf early; sleep 30".into(),
        args: None,
        cwd: None,
        timeout_secs: Some(1),
    };
    let answer = Test::ask(&home, &ask).await;
    let EnvAnswer::Exec {
        stdout,
        timed_out,
        exit_code,
        ..
    } = answer
    else {
        std::panic!("not an exec answer");
    };
    assert!(timed_out);
    assert_eq!(stdout, "early");
    assert_eq!(exit_code, None);
}

#[tokio::test]
async fn files_are_written_created_and_read_in_parts() {
    let home = Test::home("files");
    let path = Test::path(&home, "deep/file.txt");
    let write = EnvAsk::WriteFile {
        path: path.clone(),
        content: "hello world".into(),
        create_dirs: Some(true),
    };
    assert_eq!(
        Test::ask(&home, &write).await,
        EnvAnswer::WriteFile { bytes: 11 }
    );
    let read = EnvAsk::ReadFile {
        path: path.clone(),
        offset: Some(6),
        limit: Some(5),
    };
    assert_eq!(
        Test::ask(&home, &read).await,
        EnvAnswer::ReadFile {
            content: "world".into(),
            size: 11,
            offset: 6,
            truncated: false,
        }
    );
    let read = EnvAsk::ReadFile {
        path,
        offset: None,
        limit: Some(4),
    };
    assert_eq!(
        Test::ask(&home, &read).await,
        EnvAnswer::ReadFile {
            content: "hell".into(),
            size: 11,
            offset: 0,
            truncated: true,
        }
    );
}

#[tokio::test]
async fn list_dir_sorts_and_names_entry_kinds() {
    let home = Test::home("list");
    let path = Test::path(&home, "folder");
    let folder = Path::new(&path);
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    std::fs::write(folder.join("b"), "123").unwrap();
    std::fs::write(folder.join("a"), "1").unwrap();
    std::os::unix::fs::symlink("b", folder.join("link")).unwrap();
    let ask = EnvAsk::ListDir { path };
    let answer = Test::ask(&home, &ask).await;
    let EnvAnswer::ListDir { entries, truncated } = answer else {
        std::panic!("not a list answer");
    };
    assert!(!truncated);
    let names: Vec<&str> = entries.iter().map(losos_t3_core::DirEntry::name).collect();
    assert_eq!(names, ["a", "b", "link", "sub"]);
    let kinds: Vec<&str> = entries.iter().map(losos_t3_core::DirEntry::kind).collect();
    assert_eq!(kinds, ["file", "file", "symlink", "dir"]);
    assert_eq!((entries[0].size(), entries[1].size()), (1, 3));
}
