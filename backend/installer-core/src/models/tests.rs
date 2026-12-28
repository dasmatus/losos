use super::{Model, MODELS};
use alloc::format;
use alloc::string::ToString;

fn model(file: &str) -> &Model {
    MODELS.iter().find(|m| m.file() == file).expect("a model")
}

#[test]
fn aria2_args_fetch_the_named_file_into_the_directory() {
    let args = model("selfie_segmenter.tflite").aria2_args("/run/models");
    assert_eq!(args[0], "aria2c");
    assert!(args.contains(&"--out=selfie_segmenter.tflite".to_string()));
    assert!(args.contains(&"--dir=/run/models".to_string()));
    assert!(args.iter().any(|a| a.ends_with("/selfie_segmenter.tflite")));
    // One attempt: the format step must not turn into a retry loop.
    assert!(args.contains(&"--max-tries=1".to_string()));
}

#[test]
fn hashes_are_sha256_hex() {
    for m in &MODELS {
        assert_eq!(m.sha256().len(), 64, "{}", m.file());
        assert!(
            m.sha256()
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "{}",
            m.file()
        );
    }
}

#[test]
fn seeding_matches_only_the_models_own_hash() {
    let m = model("model.onnx");
    let own = format!("{}  model.onnx\n", m.sha256());
    assert!(m.seeded(&own));
    let other = model("selfie_segmenter.tflite").sha256().to_string();
    assert!(!m.seeded(&format!("{other}  model.onnx\n")));
    assert!(!m.seeded(""));
    assert!(!m.seeded("not-a-hash  model.onnx\n"));
}
