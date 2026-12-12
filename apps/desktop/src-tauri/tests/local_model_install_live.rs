// Live install check: runs the real download against Hugging Face.
//
// `#[ignore]`d because it needs the network and writes ~85 MB. It is the only
// test that proves the pinned digests, the URL policy, and the tokenizer
// conversion all agree with what the worker will later load — the unit tests
// use synthetic bytes and cannot catch a pin that no longer matches upstream.
//
//   cargo test -p alpha-forge --test local_model_install_live -- --ignored --nocapture

use alpha_forge_lib::services::local_model_service;

#[tokio::test]
#[ignore = "downloads ~85 MB from Hugging Face"]
async fn installs_the_english_model_and_converts_its_tokenizer() {
    let dir = std::env::temp_dir().join(format!("af-live-install-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();

    let report = local_model_service::install(&dir, &local_model_service::manifest(), "en")
        .await
        .expect("install must succeed against upstream");

    println!(
        "downloaded={:?} already={:?} bytes={}",
        report.downloaded, report.already_present, report.bytes_written
    );
    assert!(dir.join("en.onnx").is_file());
    assert!(dir.join("en.tokenizer.json").is_file());
    assert!(
        report.bytes_written > 80_000_000,
        "the int8 graph is ~83 MB"
    );

    // Second call: idempotent, no request, nothing downloaded.
    let again = local_model_service::install(&dir, &local_model_service::manifest(), "en")
        .await
        .expect("re-install must succeed");
    assert_eq!(again.downloaded, Vec::<String>::new());
    assert_eq!(again.already_present.len(), 2);

    // The installed tokenizer is the converted form, not the published one.
    let published = std::fs::read_to_string(dir.join("en.tokenizer.json")).unwrap();
    let value: serde_json::Value = serde_json::from_str(&published).unwrap();
    assert_eq!(value["version"], "2.0");
    assert_eq!(value["padding"], serde_json::Value::Null);

    // Chinese is refused with the export instruction, not a 404.
    let error = local_model_service::install(&dir, &local_model_service::manifest(), "zh")
        .await
        .expect_err("zh cannot be downloaded");
    println!("zh -> {}", error);
    assert!(error.to_string().contains("export-sentiment-onnx.py"));

    let _ = std::fs::remove_dir_all(&dir);
}
