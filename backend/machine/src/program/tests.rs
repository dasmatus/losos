use super::Run;
use losos_machine_core::Program;

#[tokio::test]
async fn what_a_program_writes_is_kept_only_while_it_fits() {
    let file = std::env::temp_dir().join(format!("losos-machine-{}", std::process::id()));
    let zeros = |bytes| Run(Program::new("head", &["-c", bytes, "/dev/zero"])).command();
    Run::into_file(zeros("100"), &file, 100)
        .await
        .expect("it fits");
    assert_eq!(std::fs::metadata(&file).expect("kept").len(), 100);

    let long = Run::into_file(zeros("101"), &file, 100).await;
    assert!(long.expect_err("too long").to_string().contains("larger"));
    assert!(!file.exists());

    // One that never ends is stopped.
    let endless = Run(Program::new("cat", &["/dev/zero"])).command();
    assert!(Run::into_file(endless, &file, 100).await.is_err());

    let failing = Run(Program::new("cat", &["/no/such/file"])).command();
    assert!(Run::into_file(failing, &file, 100).await.is_err());
    let _ = std::fs::remove_file(&file);
}
