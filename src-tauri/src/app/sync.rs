mod adapters;
mod replica;
use super::Store;
use parking_lot::Mutex;
use replica::{Key, Replica, Result, Storage};
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{AppHandle, Manager, WebviewWindow};
use uuid::Uuid;

const SERVICE: &str = "com.ssbun.beluga.sync.v1";
const CONFIG: &str = "sync.json";
#[derive(Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default)]
    plain_id: Option<String>,
    folder: PathBuf,
    device: String,
    groups: Vec<String>,
    auto: bool,
}
#[derive(Default)]
struct ManagerState {
    config: Option<Config>,
    generated: Option<Key>,
    last: Option<i64>,
    error: Option<&'static str>,
    conflicts: Vec<Value>,
    choices: BTreeMap<String, bool>,
    devices: usize,
}
static MANAGER: Mutex<ManagerState> = Mutex::new(ManagerState {
    config: None,
    generated: None,
    last: None,
    error: None,
    conflicts: vec![],
    choices: BTreeMap::new(),
    devices: 0,
});

fn persist(dir: &Path, config: &Option<Config>) -> Result<()> {
    replica::atomic(
        &dir.join(CONFIG),
        &serde_json::to_vec(config).map_err(|_| "invalid")?,
    )
}
fn secret(c: &Config) -> Result<Key> {
    if c.plain_id.is_some() {
        return Err("mode");
    }
    get_generic_password(SERVICE, &c.device)
        .map_err(|_| "keychain")?
        .try_into()
        .map_err(|_| "keychain")
}
impl ManagerState {
    fn status(&self) -> Value {
        json!({"config":self.config,"last":self.last,"error":self.error,"conflict":self.conflicts.first(),"devices":self.devices})
    }
    fn run(&mut self, app: &AppHandle) -> Result<()> {
        let state = app.state::<Store>();
        let c = self.config.as_ref().ok_or("invalid")?;
        if c.groups.is_empty() {
            return Err("invalid");
        }
        let key;
        let storage = match &c.plain_id {
            Some(id) => Storage::Plain(Uuid::parse_str(id).map_err(|_| "mode")?),
            None => {
                key = secret(c)?;
                Storage::Encrypted(&key)
            }
        };
        let root = c.folder.join("Beluga Sync");
        let r = Replica {
            root: &root,
            local: &state.dir,
            device: Uuid::parse_str(&c.device).map_err(|_| "invalid")?,
            storage,
        };
        storage.verify(&root)?;
        self.devices = 0;
        self.conflicts.clear();
        for group in adapters::GROUPS {
            if !c.groups.iter().any(|s| s == group) {
                continue;
            }
            let local = adapters::capture(&state, group)?;
            let plan = r.plan(group, &local, &self.choices)?;
            self.devices = self.devices.max(plan.devices);
            if !plan.conflicts.is_empty() {
                self.conflicts.extend(plan.conflicts);
                continue;
            }
            adapters::apply(app, &state, group, &local, plan.values())?;
            // The checkpoint is the durable outbox. A missing/stale own file
            // is republished on the next pass, including after an interrupted rename.
            r.checkpoint(group, &plan)?;
            r.publish(group, &plan)?;
        }
        if self.conflicts.is_empty() {
            self.choices.clear();
            self.last = Some(chrono::Utc::now().timestamp());
        }
        Ok(())
    }
    fn tick(&mut self, app: &AppHandle) {
        self.error = self.run(app).err();
    }
    fn command(&mut self, app: &AppHandle, action: &str, data: Value) -> Result<Value> {
        let state = app.state::<Store>();
        match action {
            "status" => return Ok(self.status()),
            "generate" if self.config.is_none() => {
                let key = replica::random()?;
                self.generated = Some(key);
                return Ok(json!(replica::encode(&key)));
            }
            "reveal" => {
                return Ok(json!(replica::encode(&secret(
                    self.config.as_ref().ok_or("invalid")?
                )?)))
            }
            "disconnect" => {
                let old = self.config.as_ref().ok_or("invalid")?;
                persist(&state.dir, &None)?;
                let failed = old.plain_id.is_none()
                    && delete_generic_password(SERVICE, &old.device).is_err();
                *self = Self::default();
                if failed {
                    self.error = Some("keychain")
                };
                return Ok(self.status());
            }
            "resolve" => {
                let id = data["id"].as_str().ok_or("invalid")?;
                if !self.conflicts.iter().any(|v| v["id"] == id) {
                    return Err("changed");
                }
                self.choices
                    .insert(id.into(), data["second"].as_bool().ok_or("invalid")?);
                let prior = self.conflicts.clone();
                self.tick(app);
                if self.error.is_some() {
                    self.choices.remove(data["id"].as_str().ok_or("invalid")?);
                    self.conflicts = prior;
                }
                return Ok(self.status());
            }
            "run" => (),
            "create" | "join" | "options" => {
                let groups: Vec<String> =
                    serde_json::from_value(data["groups"].clone()).map_err(|_| "invalid")?;
                if groups
                    .iter()
                    .any(|k| !adapters::GROUPS.contains(&k.as_str()))
                {
                    return Err("invalid");
                }
                let auto = data["auto"].as_bool().ok_or("invalid")?;
                let next = if action == "options" {
                    let mut c = self.config.clone().ok_or("invalid")?;
                    c.groups = groups;
                    c.auto = auto;
                    c
                } else {
                    if self.config.is_some() {
                        return Err("invalid");
                    }
                    let plain = data["plaintext"] == true;
                    if plain && (data["confirmed"] != true || !data["key"].is_null()) {
                        return Err("mode");
                    }
                    let key = if plain {
                        None
                    } else {
                        let key = replica::decode(data["key"].as_str().ok_or("key")?)?;
                        if action == "create" && self.generated != Some(key) {
                            return Err("key");
                        }
                        Some(key)
                    };
                    let Some(folder) = rfd::FileDialog::new().pick_folder() else {
                        return Ok(self.status());
                    };
                    let folder = folder.canonicalize().map_err(|_| "folder")?;
                    if folder.starts_with(&state.dir) {
                        return Err("folder");
                    }
                    let root = folder.join("Beluga Sync");
                    let storage = match &key {
                        Some(key) => Storage::Encrypted(key),
                        None if action == "create" => Storage::Plain(Uuid::new_v4()),
                        None => Storage::Plain(Storage::join_plain(&root)?),
                    };
                    if action == "create" {
                        storage.create(&root)?;
                    } else {
                        storage.verify(&root)?;
                    }
                    let device = Uuid::new_v4().to_string();
                    let plain_id = match storage {
                        Storage::Plain(id) => Some(id.to_string()),
                        Storage::Encrypted(key) => {
                            set_generic_password(SERVICE, &device, key).map_err(|_| "keychain")?;
                            None
                        }
                    };
                    Config {
                        plain_id,
                        folder,
                        device,
                        auto,
                        groups,
                    }
                };
                persist(&state.dir, &Some(next.clone()))?;
                self.config = Some(next);
                self.generated = None;
                self.choices.clear();
                self.conflicts.clear();
                self.last = None;
                if action == "options" {
                    self.error = None;
                    return Ok(self.status());
                }
            }
            _ => return Err("invalid"),
        }
        self.tick(app);
        Ok(self.status())
    }
}

#[tauri::command]
pub(super) async fn device_sync(
    app: AppHandle,
    window: WebviewWindow,
    action: String,
    data: Option<Value>,
) -> Result<Value> {
    if window.label() != "main" {
        return Err("invalid");
    }
    tauri::async_runtime::spawn_blocking(move || {
        MANAGER
            .lock()
            .command(&app, &action, data.unwrap_or_default())
    })
    .await
    .map_err(|_| "invalid")?
}

pub(super) fn start(app: AppHandle) {
    let path = app.state::<Store>().dir.join(CONFIG);
    if path.exists() {
        match replica::read(&path).and_then(|v| serde_json::from_slice(&v).map_err(|_| "invalid")) {
            Ok(c) => MANAGER.lock().config = c,
            Err(e) => MANAGER.lock().error = Some(e),
        }
    }
    std::thread::spawn(move || loop {
        {
            let mut manager = MANAGER.lock();
            if manager.error != Some("keychain")
                && manager
                    .config
                    .as_ref()
                    .is_some_and(|c| c.auto && !c.groups.is_empty())
            {
                manager.tick(&app);
            }
        }
        std::thread::sleep(Duration::from_secs(30));
    });
}
