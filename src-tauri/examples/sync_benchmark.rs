//! Run with cargo run --offline -p beluga --example sync_benchmark
#[path = "../src/app/sync/replica.rs"]
mod replica;
use replica::*;
use serde_json::json;
use std::{fs, time::Instant};
use uuid::Uuid;

fn main() -> Result<()> {
    exercise(false)?;
    exercise(true)
}
fn exercise(plain: bool) -> Result<()> {
    println!("plaintext: {plain}");
    let tmp = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&tmp).unwrap();
    let root = tmp.join("vault");
    let a = tmp.join("A");
    let b = tmp.join("B");
    fs::create_dir(&a).unwrap();
    fs::create_dir(&b).unwrap();
    let key = decode(&encode(&random()?))?;
    let storage = if plain {
        Storage::Plain(Uuid::new_v4())
    } else {
        Storage::Encrypted(&key)
    };
    storage.create(&root)?;
    let peer = if plain {
        Storage::Plain(Storage::join_plain(&root)?)
    } else {
        Storage::Encrypted(&key)
    };
    assert!(storage.create(&root).is_err());
    let first = Replica {
        root: &root,
        local: &a,
        storage,
        device: Uuid::new_v4(),
    };
    let second = Replica {
        root: &root,
        local: &b,
        storage: peer,
        device: Uuid::new_v4(),
    };
    let pass = |r: &Replica, values: &Values| -> Result<Values> {
        let p = r.plan("snippets", values, &Default::default())?;
        assert!(p.conflicts.is_empty());
        assert!(p.devices <= 2);
        r.checkpoint("snippets", &p)?;
        r.publish("snippets", &p)?;
        Ok(p.values())
    };
    let mut left: Values = (0..1000)
        .map(|i| {
            (
                format!("key-{i}"),
                json!({"template":format!("echo sample-{i}")}),
            )
        })
        .collect();
    let start = Instant::now();
    pass(&first, &left)?;
    let mut right = pass(&second, &Values::new())?;
    assert_eq!(left, right);
    println!("1000 objects, initial two replicas: {:?}", start.elapsed());
    left.remove("key-1");
    right.insert("independent".into(), json!(true));
    left = pass(&first, &left)?;
    right = pass(&second, &right)?;
    left = pass(&first, &left)?;
    assert_eq!(left, right);
    assert!(!left.contains_key("key-1"));
    left.insert("key-2".into(), json!("local"));
    right.insert("key-2".into(), json!("remote"));
    pass(&first, &left)?;
    let conflict = second.plan("snippets", &right, &Default::default())?;
    assert_eq!(conflict.conflicts.len(), 1);
    let token = conflict.conflicts[0]["id"].as_str().unwrap().to_owned();
    let resolved = second.plan("snippets", &right, &[(token, true)].into())?;
    second.checkpoint("snippets", &resolved)?;
    second.publish("snippets", &resolved)?;
    assert_eq!(pass(&first, &left)?, resolved.values());
    let mut samples = vec![];
    for _ in 0..51 {
        let start = Instant::now();
        assert_eq!(pass(&first, &left)?, left);
        samples.push(start.elapsed());
    }
    samples.remove(0);
    samples.sort();
    println!(
        "1000 objects, 50 warm passes: p50 {:?}, p95 {:?}",
        samples[24], samples[47]
    );
    // Simulate quitting after checkpoint but before publishing.
    left.insert(
        "new-id".into(),
        json!({"trigger":"greet","template":"echo first"}),
    );
    let pending = first.plan("snippets", &left, &Default::default())?;
    first.checkpoint("snippets", &pending)?;
    right = resolved.values();
    right.insert(
        "other-id".into(),
        json!({"trigger":"greet","template":"echo second"}),
    );
    right = pass(&second, &right)?;
    let collision = first.plan("snippets", &left, &Default::default())?;
    assert_eq!(collision.conflicts.len(), 1);
    let id = collision.conflicts[0]["id"].as_str().unwrap().to_owned();
    let fix = first.plan("snippets", &left, &[(id, false)].into())?;
    first.checkpoint("snippets", &fix)?;
    first.publish("snippets", &fix)?;
    assert_eq!(pass(&second, &right)?, fix.values());
    assert!(fix.values().contains_key("new-id"));
    assert!(!fix.values().contains_key("other-id"));
    let mut project_side = fix.values();
    let mut edited = project_side.clone();
    project_side.remove("new-id");
    edited.insert(
        "new-id".into(),
        json!({"id":"new-id","trigger":"greet","template":"echo changed","project":null}),
    );
    pass(&second, &edited)?;
    let moved = first.plan("snippets", &project_side, &Default::default())?;
    let token = moved.conflicts[0]["id"].as_str().unwrap().to_owned();
    for keep_remote in [false, true] {
        let decision = first.plan(
            "snippets",
            &project_side,
            &[(token.clone(), keep_remote)].into(),
        )?;
        assert!(decision.conflicts.is_empty());
        let mut rows = vec![json!({"id":"new-id","project":"/example","template":"local"})];
        if let Some(global) = decision.values().get("new-id") {
            rows.push(global.clone());
        }
        preserve_project_ids(&mut rows);
        assert_eq!(rows[0]["template"], "local");
        assert_eq!(rows[0]["project"], "/example");
        assert_eq!(rows[0]["id"] != "new-id", keep_remote);
        if keep_remote {
            assert_eq!(rows[1]["id"], "new-id");
        } else {
            assert_eq!(rows.len(), 1);
        }
    }
    println!("project move vs global edit: both resolutions ok");
    if plain {
        let file = root.join(format!("snippets-{}.json", first.device));
        let data = read(&file)?;
        let parsed: serde_json::Value = serde_json::from_slice(&data).unwrap();
        assert_eq!(parsed["key-3"]["value"]["template"], "echo sample-3");
        assert!(Storage::Encrypted(&key).verify(&root).is_err());
        assert!(Storage::Plain(Uuid::new_v4()).verify(&root).is_err());
        atomic(&file, b"{")?;
        assert!(second
            .plan("snippets", &right, &Default::default())
            .is_err());
        atomic(&root.join("vault.v1"), b"mixed")?;
        assert!(storage.verify(&root).is_err());
        fs::remove_dir_all(tmp).unwrap();
        println!("readable JSON, mixed formats, changed folder and malformed JSON: ok");
        return Ok(());
    }
    assert!(Storage::join_plain(&root).is_err());
    assert!(verify(&root, &random()?).is_err());
    let file = root.join(format!("snippets-{}.enc", first.device));
    let mut bytes = read(&file)?;
    assert!(!String::from_utf8_lossy(&bytes).contains("sample-"));
    bytes[17] ^= 1;
    atomic(&file, &bytes)?;
    assert!(second
        .plan("snippets", &right, &Default::default())
        .is_err());
    fs::remove_dir_all(tmp).unwrap();
    println!("merge, deletion, conflict, convergence, wrong key, tamper: ok");
    Ok(())
}
