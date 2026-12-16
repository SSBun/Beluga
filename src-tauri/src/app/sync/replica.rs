//! Authenticated, per-device replicas. No cloud I/O on terminal threads.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ring::{
    aead, digest,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, &'static str>;
pub type Values = BTreeMap<String, Value>;
pub type Key = [u8; 32];

// A snippet moved into a local project can share an ID with a concurrent
// global edit. Preserve both and keep the synced identity on the global row.
pub fn preserve_project_ids(rows: &mut [Value]) {
    let ids: std::collections::HashSet<String> = rows
        .iter()
        .filter(|row| row["project"].is_null())
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect();
    for row in rows {
        if row["project"].is_string() && row["id"].as_str().is_some_and(|id| ids.contains(id)) {
            row["id"] = json!(Uuid::new_v4().to_string());
        }
    }
}
const LIMIT: usize = 16 * 1024 * 1024;
pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).map_err(|_| "crypto")?;
    Ok(bytes)
}
pub fn encode(key: &Key) -> String {
    B64.encode(key)
}
pub fn decode(text: &str) -> Result<Key> {
    B64.decode(text.trim())
        .map_err(|_| "key")?
        .try_into()
        .map_err(|_| "key")
}
pub fn hash(bytes: &[u8]) -> String {
    B64.encode(digest::digest(&digest::SHA256, bytes))
}
fn cipher(key: &Key) -> Result<aead::LessSafeKey> {
    Ok(aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::CHACHA20_POLY1305, key).map_err(|_| "crypto")?,
    ))
}
fn seal(key: &Key, label: &str, mut data: Vec<u8>) -> Result<Vec<u8>> {
    let nonce = random::<12>()?;
    cipher(key)?
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(label.as_bytes()),
            &mut data,
        )
        .map_err(|_| "crypto")?;
    if data.len() + 12 > LIMIT {
        return Err("size");
    }
    Ok([nonce.as_slice(), data.as_slice()].concat())
}
fn open(key: &Key, label: &str, mut data: Vec<u8>) -> Result<Vec<u8>> {
    if data.len() < 28 {
        return Err("key");
    }
    let (nonce, body) = data.split_at_mut(12);
    Ok(cipher(key)?
        .open_in_place(
            aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| "key")?,
            aead::Aad::from(label.as_bytes()),
            body,
        )
        .map_err(|_| "key")?
        .to_vec())
}
pub fn read(path: &Path) -> Result<Vec<u8>> {
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "folder")?;
    if !file.metadata().map_err(|_| "folder")?.is_file() {
        return Err("folder");
    }
    let mut data = Vec::new();
    file.take(LIMIT as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| "folder")?;
    if data.len() > LIMIT {
        return Err("size");
    }
    Ok(data)
}
pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let temp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|_| "folder")?;
    let result = f
        .write_all(data)
        .and_then(|_| f.sync_all())
        .and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|_| "folder")
}
/// Local configuration pins the format. Never fall back after a decryption error.
#[derive(Clone, Copy)]
pub enum Storage<'a> {
    Encrypted(&'a Key),
    Plain(Uuid),
}
impl Storage<'_> {
    pub fn join_plain(root: &Path) -> Result<Uuid> {
        if !fs::symlink_metadata(root).is_ok_and(|m| m.is_dir())
            || root.join("vault.v1").try_exists().map_err(|_| "folder")?
        {
            return Err("mode");
        }
        let marker: Value =
            serde_json::from_slice(&read(&root.join("plaintext.json"))?).map_err(|_| "mode")?;
        if marker["format"] != "beluga-plain-v1" {
            return Err("mode");
        }
        Uuid::parse_str(marker["id"].as_str().ok_or("mode")?).map_err(|_| "mode")
    }
    pub fn create(self, root: &Path) -> Result<()> {
        match self {
            Self::Encrypted(key) => create(root, key),
            Self::Plain(id) => {
                fs::create_dir(root).map_err(|_| "exists")?;
                atomic(
                    &root.join("plaintext.json"),
                    json!({"format":"beluga-plain-v1","id":id})
                        .to_string()
                        .as_bytes(),
                )
            }
        }
    }
    pub fn verify(self, root: &Path) -> Result<()> {
        match self {
            Self::Encrypted(key) => verify(root, key),
            Self::Plain(id) if Self::join_plain(root)? == id => Ok(()),
            _ => Err("mode"),
        }
    }
    fn extension(self) -> &'static str {
        match self {
            Self::Encrypted(_) => ".enc",
            Self::Plain(_) => ".json",
        }
    }
    fn serialize(self, label: &str, map: &Map) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec(map).map_err(|_| "invalid")?;
        match self {
            Self::Encrypted(key) => seal(key, label, bytes),
            Self::Plain(_) => Ok(bytes),
        }
    }
}

fn create(root: &Path, key: &Key) -> Result<()> {
    fs::create_dir(root).map_err(|_| "exists")?;
    atomic(
        &root.join("vault.v1"),
        &seal(key, "Beluga/v1", b"Beluga".to_vec())?,
    )
}
pub fn verify(root: &Path, key: &Key) -> Result<()> {
    if !fs::symlink_metadata(root).is_ok_and(|m| m.is_dir()) {
        return Err("folder");
    }
    if root
        .join("plaintext.json")
        .try_exists()
        .map_err(|_| "folder")?
    {
        return Err("mode");
    }
    if open(key, "Beluga/v1", read(&root.join("vault.v1"))?)? != b"Beluga" {
        return Err("key");
    }
    Ok(())
}

#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
struct Entry {
    clock: BTreeMap<Uuid, u64>,
    value: Value,
}
type Map = BTreeMap<String, Entry>;
impl Entry {
    fn covers(&self, other: &Self) -> bool {
        other
            .clock
            .iter()
            .all(|(d, n)| self.clock.get(d).copied().unwrap_or(0) >= *n)
    }
    fn join(&mut self, other: &Self) {
        for (d, n) in &other.clock {
            let x = self.clock.entry(*d).or_default();
            *x = (*x).max(*n);
        }
    }
    fn edit(&mut self, device: Uuid, value: Value) -> Result<()> {
        let n = self.clock.entry(device).or_default();
        *n = n.checked_add(1).ok_or("invalid")?;
        self.value = value;
        Ok(())
    }
}

pub struct Replica<'a> {
    pub root: &'a Path,
    pub local: &'a Path,
    pub device: Uuid,
    pub storage: Storage<'a>,
}
pub struct Plan {
    next: Map,
    pub conflicts: Vec<Value>,
    pub devices: usize,
    publish: bool,
    checkpoint: bool,
}
impl Plan {
    pub fn values(&self) -> Values {
        self.next
            .iter()
            .filter(|(_, e)| !e.value.is_null())
            .map(|(k, e)| (k.clone(), e.value.clone()))
            .collect()
    }
}
impl Replica<'_> {
    fn name(&self, group: &str) -> String {
        format!("{group}-{}{}", self.device, self.storage.extension())
    }
    fn load(&self, path: &Path, name: &str) -> Result<Map> {
        let bytes = match self.storage {
            Storage::Encrypted(key) => open(key, name, read(path)?)?,
            Storage::Plain(_) => read(path)?,
        };
        let map: Map = serde_json::from_slice(&bytes).map_err(|_| "invalid")?;
        if map.len() > 20000
            || map
                .values()
                .any(|e| e.clock.is_empty() || e.clock.len() > 256)
        {
            return Err("size");
        }
        Ok(map)
    }
    pub fn plan(
        &self,
        group: &str,
        local: &Values,
        choices: &BTreeMap<String, bool>,
    ) -> Result<Plan> {
        self.storage.verify(self.root)?;
        let name = self.name(group);
        let base_path = self.local.join(&name);
        let base = if base_path.try_exists().map_err(|_| "folder")? {
            self.load(&base_path, &format!("base/{name}"))?
        } else {
            Map::new()
        };
        let mut next = base.clone();
        for (k, e) in &mut next {
            let value = local.get(k).unwrap_or(&Value::Null);
            if &e.value != value {
                e.edit(self.device, value.clone())?;
            }
        }
        for (k, v) in local {
            if !next.contains_key(k) {
                next.entry(k.clone())
                    .or_default()
                    .edit(self.device, v.clone())?;
            }
        }
        let mut paths = vec![];
        for f in fs::read_dir(self.root).map_err(|_| "folder")? {
            let f = f.map_err(|_| "folder")?;
            let file = f.file_name().to_string_lossy().into_owned();
            if file.starts_with(&format!("{group}-")) && file.ends_with(self.storage.extension()) {
                if paths.len() >= 128 {
                    return Err("size");
                }
                paths.push((file, f.path()));
            }
        }
        paths.sort();
        let mut own = None;
        let mut conflicts = vec![];
        let mut total = 0;
        // Reduce all replicas to non-dominated versions before resolving a conflict.
        let mut versions: BTreeMap<String, Vec<Entry>> =
            next.into_iter().map(|(k, e)| (k, vec![e])).collect();
        for (file, path) in &paths {
            total += fs::symlink_metadata(path).map_err(|_| "folder")?.len();
            if total > 64 * 1024 * 1024 {
                return Err("size");
            }
            let remote = self.load(path, file)?;
            if file == &name {
                own = Some(remote.clone());
            }
            for (k, e) in remote {
                let list = versions.entry(k).or_default();
                if list
                    .iter()
                    .any(|x| x.covers(&e) && e.covers(x) && x.value != e.value)
                {
                    return Err("invalid");
                }
                if list.iter().any(|x| x.covers(&e)) {
                    continue;
                }
                list.retain(|x| !e.covers(x));
                list.push(e);
            }
        }
        let mut next = Map::new();
        for (k, list) in versions {
            let mut winner = list[0].clone();
            for other in list.iter().skip(1) {
                if winner.value != other.value {
                    let token = hash(
                        &serde_json::to_vec(&(group, &k, &winner, other)).map_err(|_| "invalid")?,
                    );
                    if let Some(&remote) = choices.get(&token) {
                        winner.join(other);
                        let selected = if remote {
                            other.value.clone()
                        } else {
                            winner.value.clone()
                        };
                        winner.edit(self.device, selected)?;
                    } else {
                        conflicts.push(json!({"id":token,"group":group,"name":k,"a":winner.value,"b":other.value}));
                        break;
                    }
                } else {
                    winner.join(other);
                }
            }
            next.insert(k, winner);
        }
        // Different snippet IDs can still claim the same global trigger.
        if group == "snippets" && conflicts.is_empty() {
            let mut by_trigger = BTreeMap::<String, String>::new();
            for id in next.keys().cloned().collect::<Vec<_>>() {
                let Some(trigger) = next[&id].value["trigger"].as_str().map(str::to_owned) else {
                    continue;
                };
                if let Some(prior) = by_trigger.insert(trigger.clone(), id.clone()) {
                    let a = &next[&prior];
                    let b = &next[&id];
                    let token =
                        hash(&serde_json::to_vec(&(group, &trigger, a, b)).map_err(|_| "invalid")?);
                    if let Some(&second) = choices.get(&token) {
                        let remove = if second {
                            prior
                        } else {
                            by_trigger.insert(trigger, prior);
                            id
                        };
                        next.get_mut(&remove)
                            .ok_or("invalid")?
                            .edit(self.device, Value::Null)?;
                    } else {
                        conflicts.push(json!({"id":token,"group":group,"name":trigger,"a":a.value,"b":b.value}));
                        break;
                    }
                }
            }
        }
        if next.len() > 20000
            || next.values().any(|e| e.clock.len() > 256)
            || serde_json::to_vec(&next).map_err(|_| "invalid")?.len() + 28 > LIMIT
        {
            return Err("size");
        }
        Ok(Plan {
            publish: own.as_ref() != Some(&next),
            checkpoint: base != next,
            devices: paths.len() + usize::from(own.is_none()),
            next,
            conflicts,
        })
    }
    pub fn publish(&self, group: &str, plan: &Plan) -> Result<()> {
        if !plan.conflicts.is_empty() {
            return Err("conflict");
        }
        if plan.publish {
            self.storage.verify(self.root)?;
            let name = self.name(group);
            atomic(
                &self.root.join(&name),
                &self.storage.serialize(&name, &plan.next)?,
            )?;
        }
        Ok(())
    }
    pub fn checkpoint(&self, group: &str, plan: &Plan) -> Result<()> {
        if plan.checkpoint {
            let name = self.name(group);
            atomic(
                &self.local.join(&name),
                &self
                    .storage
                    .serialize(&format!("base/{name}"), &plan.next)?,
            )?;
        }
        Ok(())
    }
}
