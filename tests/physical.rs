use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_simporter");
const DEVICES: &str = r#"[
  {"id": "39251FDJH00EH2", "name": "Pixel_8 (39251FDJH00EH2)", "platform": "android",
   "running": true, "physical": true, "serial": "39251FDJH00EH2"},
  {"id": "Pixel_9_Agent_1", "name": "Pixel_9_Agent_1", "platform": "android"},
  {"id": "Pixel_9", "name": "Pixel_9", "platform": "android"}
]"#;

#[test]
fn a_physical_phone_is_claimed_only_by_name() {
    let home = sandbox("by-name");
    let automatic = run(
        &home,
        &["claim", "--platform", "android", "--owner", "a", "--json"],
    );
    assert_eq!(automatic.status.code(), Some(0), "{}", text(&automatic));
    let payload: serde_json::Value = serde_json::from_slice(&automatic.stdout).unwrap();
    assert_eq!(payload["device"]["id"], "Pixel_9_Agent_1");

    let exhausted = run(
        &home,
        &["claim", "--platform", "android", "--owner", "b", "--json"],
    );
    assert_eq!(exhausted.status.code(), Some(3), "{}", text(&exhausted));

    let explicit = run(
        &home,
        &[
            "claim",
            "--platform",
            "android",
            "--device",
            "39251FDJH00EH2",
            "--owner",
            "c",
            "--json",
        ],
    );
    assert_eq!(explicit.status.code(), Some(0), "{}", text(&explicit));
    let payload: serde_json::Value = serde_json::from_slice(&explicit.stdout).unwrap();
    assert_eq!(payload["device"]["id"], "39251FDJH00EH2");
    assert_eq!(payload["device"]["serial"], "39251FDJH00EH2");

    let second = run(
        &home,
        &[
            "claim",
            "--platform",
            "android",
            "--device",
            "39251FDJH00EH2",
            "--owner",
            "d",
        ],
    );
    assert_eq!(second.status.code(), Some(1), "{}", text(&second));
    assert!(
        text(&second).contains("already claimed by c"),
        "{}",
        text(&second)
    );
}

#[test]
fn status_shows_the_phone_in_the_physical_pool_and_humans_stay_unmanaged() {
    let home = sandbox("status");
    let status = run(&home, &["status", "--json"]);
    let payload: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let pools: Vec<(String, String)> = payload["devices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|device| {
            (
                device["id"].as_str().unwrap().to_string(),
                device["pool"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(pools.contains(&("39251FDJH00EH2".to_string(), "physical".to_string())));
    assert!(pools.contains(&("Pixel_9_Agent_1".to_string(), "agent".to_string())));
    assert!(pools.contains(&("Pixel_9".to_string(), "unmanaged".to_string())));

    let refused = run(
        &home,
        &[
            "claim",
            "--platform",
            "android",
            "--device",
            "Pixel_9",
            "--owner",
            "e",
        ],
    );
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
}

fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .env("SIMPORTER_HOME", home)
        .env("SIMPORTER_DEVICE_SOURCE", home.join("devices.json"))
        .env_remove("SIMPORTER_OWNER")
        .args(args)
        .output()
        .unwrap()
}

fn sandbox(label: &str) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".tmp/it-physical")
        .join(format!("{label}-{}-{seq}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("devices.json"), DEVICES).unwrap();
    std::fs::write(
        path.join("config.json"),
        format!(
            r#"{{"port_range_start": {}, "port_range_end": {}}}"#,
            18801 + seq * 10,
            18810 + seq * 10
        ),
    )
    .unwrap();
    path
}

fn text(output: &Output) -> String {
    format!(
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}
