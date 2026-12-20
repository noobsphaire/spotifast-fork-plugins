//! The manager owns a background worker. The renderer only takes a snapshot
//! of the catalog and the active effect's sampled curve.
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, mpsc},
    time::Duration,
};
use wasmtime::{Config, Engine, Instance, Module, Store, StoreLimitsBuilder};

pub(crate) const DEFAULT: &str = "Beautiful Lyrics";
const CHOICE: &str = "active.json";
const STYLE: &str = "beautiful-lyrics.json";
const SOFT: &[u8] = include_bytes!("../plugins/Soft Sweep.wat");

fn legacy_soft(name: &str, bytes: &[u8]) -> bool {
    name.eq_ignore_ascii_case("Soft Sweep.wat")
        && bytes
            .iter()
            .filter(|&&b| b != b'\r')
            .eq(SOFT.iter().filter(|&&b| b != b'\r'))
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Catalog {
    pub names: Vec<String>,
    pub selected: Option<String>,
    pub effect: Option<Arc<Effect>>,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub locked: bool,
    pub ready: bool,
    pub soft: bool,
}

enum Request {
    SetSoft(bool),
    Select(Option<String>),
    Install(PathBuf),
    Reload,
    Error(String),
}

fn supported(name: &str) -> bool {
    let path = Path::new(name);
    path.file_name().and_then(|s| s.to_str()) == Some(name)
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
        && path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("wat") || ext.eq_ignore_ascii_case("wasm"))
}

fn read_small(path: &Path) -> Result<Vec<u8>> {
    ensure!(path.is_file(), "File not found");
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 65536, "File exceeds the 64 KiB limit");
    Ok(bytes)
}

fn names(dir: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    if dir.try_exists()? {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if let Ok(name) = entry.file_name().into_string()
                && supported(&name)
                && entry.file_type()?.is_file()
                && !(name.eq_ignore_ascii_case("Soft Sweep.wat")
                    && read_small(&entry.path()).is_ok_and(|bytes| legacy_soft(&name, &bytes)))
            {
                files.push(name);
            }
        }
    }
    files.sort();
    files.insert(0, DEFAULT.into());
    Ok(files)
}

fn choice(dir: &Path, names: &[String]) -> Result<Option<String>> {
    let path = dir.join(CHOICE);
    if path.try_exists()? {
        return Ok(serde_json::from_slice(&read_small(&path)?)?);
    }
    // Keep the original fork's file precedence until the first explicit choice.
    Ok(Some(
        ["lyrics.wasm", "lyrics.wat"]
            .into_iter()
            .find(|name| names.iter().any(|n| n == name))
            .unwrap_or(DEFAULT)
            .to_owned(),
    ))
}

fn drop_folders(exe: &Path) -> Vec<PathBuf> {
    let Some(bin) = exe.parent() else {
        return vec![];
    };
    let mut folders = vec![bin.join("plugins")];
    // The fork ships executables in target/ and target/debug/ or target/release/.
    let target = if bin.ends_with("debug") || bin.ends_with("release") {
        bin.parent().unwrap_or(bin)
    } else {
        bin
    };
    if target.ends_with("target")
        && let Some(root) = target.parent()
        && root.join("src/plugins.rs").is_file()
    {
        folders.push(root.join("plugins"));
    }
    folders
}

#[derive(Default)]
struct Worker {
    folders: Vec<PathBuf>,
    external: std::collections::BTreeMap<String, PathBuf>,
    // Remember failures too. A broken plugin is retried on edit or manual reload.
    cached: Option<Cached>,
    catalog: Catalog,
}

struct Cached {
    name: String,
    bytes: Vec<u8>,
    result: Result<Arc<Effect>, String>,
}

impl Worker {
    fn scan(&mut self) {
        self.external.clear();
        for folder in &self.folders {
            let Ok(files) = names(folder) else { continue };
            for name in files.into_iter().skip(1) {
                let path = folder.join(&name);
                if name == "beautiful-lyrics.wat" && read_small(&path).is_ok_and(|b| b == BUILTIN) {
                    continue;
                }
                self.external.entry(name).or_insert(path);
            }
        }
    }

    fn source(&self, dir: &Path, name: &str) -> Result<Vec<u8>> {
        if name == DEFAULT {
            return Ok(if soft_style(dir)? { SOFT } else { BUILTIN }.to_vec());
        }
        ensure!(supported(name), "Invalid plugin name");
        let local = dir.join(name);
        if !local.try_exists()?
            && let Some(path) = self.external.get(name)
        {
            return read_small(path);
        }
        read_small(&local)
    }

    fn load(&mut self, name: &str, bytes: Vec<u8>) -> Result<Arc<Effect>> {
        if let Some(cache) = &self.cached
            && name == cache.name
            && bytes == cache.bytes
        {
            return cache.result.clone().map_err(anyhow::Error::msg);
        }
        let result = compile(&bytes)
            .map(|mut effect| {
                effect.name = name.to_owned();
                Arc::new(effect)
            })
            .map_err(|e| format!("Cannot load {name}. {e:#}"));
        self.cached = Some(Cached {
            name: name.to_owned(),
            bytes,
            result: result.clone(),
        });
        result.map_err(anyhow::Error::msg)
    }

    fn apply(&mut self, dir: &Path, request: Request) -> Result<String> {
        match request {
            Request::SetSoft(soft) => {
                fs::create_dir_all(dir)?;
                fastframe_file::write(&dir.join(STYLE), serde_json::to_vec(&soft)?)?;
                Ok("Beautiful Lyrics settings saved".into())
            }
            Request::Error(message) => anyhow::bail!(message),
            Request::Reload => {
                self.cached = None;
                Ok("Reloaded plugins".into())
            }
            Request::Select(selection) => {
                ensure!(
                    !dir.join("lyrics.off").try_exists()?,
                    "Remove lyrics.off to enable effects"
                );
                if let Some(name) = &selection {
                    ensure!(
                        names(dir)?.contains(name) || self.external.contains_key(name),
                        "Plugin no longer installed"
                    );
                    self.load(name, self.source(dir, name)?)?;
                }
                fs::create_dir_all(dir)?;
                fastframe_file::write(&dir.join(CHOICE), serde_json::to_vec(&selection)?)?;
                Ok(selection.map_or_else(
                    || "Lyric effects disabled".into(),
                    |s| format!("Enabled {s}"),
                ))
            }
            Request::Install(path) => {
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .filter(|s| supported(s))
                    .context("Choose a .wasm or .wat file")?;
                let bytes = read_small(&path)?;
                if legacy_soft(name, &bytes) {
                    return Ok(
                        "Soft Sweep is included in Beautiful Lyrics. Open Settings beside it."
                            .into(),
                    );
                }
                compile(&bytes).context("This file is not a compatible lyric effect")?;
                fs::create_dir_all(dir)?;
                let dest = dir.join(name);
                if dest.try_exists()? {
                    ensure!(
                        read_small(&dest)? == bytes,
                        "A different plugin already uses this name. Rename the new file first."
                    );
                    return Ok(format!("{name} is already installed"));
                }
                // Installing a file named lyrics.wat must not change legacy precedence.
                if !dir.join(CHOICE).try_exists()? {
                    let current = choice(dir, &names(dir)?)?;
                    fastframe_file::write(&dir.join(CHOICE), serde_json::to_vec(&current)?)?;
                }
                fastframe_file::write(&dest, &bytes)?;
                Ok(format!("Installed {name}. Choose Enable to use it."))
            }
        }
    }

    fn refresh(&mut self, dir: &Path, state: &mut Catalog) -> Result<()> {
        state.names = names(dir)?;
        state.locked = dir.join("lyrics.off").try_exists()?;
        let selection = choice(dir, &state.names);
        state.names.extend(self.external.keys().cloned());
        state.names[1..].sort();
        state.names.dedup();
        state.soft = soft_style(dir)?;
        if !state.locked {
            state.selected = selection?;
            if let Some(name) = state.selected.as_deref()
                && name.eq_ignore_ascii_case("Soft Sweep.wat")
                && !state.names.contains(&name.to_owned())
            {
                fastframe_file::write(&dir.join(STYLE), b"true")?;
                fastframe_file::write(&dir.join(CHOICE), serde_json::to_vec(DEFAULT)?)?;
                state.soft = true;
                state.selected = Some(DEFAULT.into());
            }
            if let Some(name) = &state.selected {
                ensure!(
                    state.names.contains(name),
                    "Selected plugin is missing. Choose another effect."
                );
                state.effect = Some(self.load(name, self.source(dir, name)?)?);
            }
        }
        Ok(())
    }

    fn update(&mut self, dir: &Path, request: Option<Request>) -> bool {
        self.scan();
        let mut next = Catalog {
            ready: true,
            ..Default::default()
        };
        if let Some(request) = request {
            next.notice = Some(
                self.apply(dir, request)
                    .unwrap_or_else(|e| format!("Plugin request failed. {e:#}")),
            );
        } else {
            next.notice = self.catalog.notice.clone();
        }
        if let Err(error) = self.refresh(dir, &mut next) {
            next.error = Some(format!("{error:#}"));
        }
        if self.catalog == next {
            return false;
        }
        self.catalog = next;
        true
    }
}

fn soft_style(dir: &Path) -> Result<bool> {
    let file = dir.join(STYLE);
    Ok(file.try_exists()? && serde_json::from_slice::<bool>(&read_small(&file)?)?)
}

struct Manager {
    send: mpsc::Sender<Request>,
    snapshot: Arc<Mutex<Arc<Catalog>>>,
}

#[derive(Default)]
pub(crate) struct Plugins {
    manager: OnceLock<Manager>,
    pub bypassed: bool,
}

impl Plugins {
    fn manager(&self, config: &Path, ctx: &egui::Context) -> &Manager {
        self.manager.get_or_init(|| {
            let dir = config.join("plugins");
            let (send, receive) = mpsc::channel();
            let snapshot = Arc::new(Mutex::new(Arc::new(Catalog::default())));
            let output = snapshot.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let mut worker = Worker {
                    folders: std::env::current_exe()
                        .map(|exe| drop_folders(&exe))
                        .unwrap_or_default(),
                    ..Worker::default()
                };
                let mut request = None;
                loop {
                    if worker.update(&dir, request) {
                        *output.lock().unwrap() = Arc::new(worker.catalog.clone());
                        ctx.request_repaint();
                    }
                    request = match receive.recv_timeout(Duration::from_secs(2)) {
                        Ok(command) => Some(command),
                        Err(mpsc::RecvTimeoutError::Timeout) => None,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    };
                }
            });
            Manager { send, snapshot }
        })
    }

    pub fn catalog(&self, config: &Path, ctx: &egui::Context) -> Arc<Catalog> {
        self.manager(config, ctx).snapshot.lock().unwrap().clone()
    }

    pub fn lyrics(&self, config: &Path, ctx: &egui::Context) -> Option<Arc<Effect>> {
        self.catalog(config, ctx).effect.clone()
    }

    pub fn select(&mut self, config: &Path, ctx: &egui::Context, name: Option<String>) {
        self.bypassed = false;
        let _ = self.manager(config, ctx).send.send(Request::Select(name));
    }

    pub fn reload(&self, config: &Path, ctx: &egui::Context) {
        let _ = self.manager(config, ctx).send.send(Request::Reload);
    }

    pub fn set_soft(&self, config: &Path, ctx: &egui::Context, soft: bool) {
        let _ = self.manager(config, ctx).send.send(Request::SetSoft(soft));
    }

    pub fn pick(&self, config: &Path, ctx: &egui::Context) {
        let send = self.manager(config, ctx).send.clone();
        let picker = rfd::AsyncFileDialog::new()
            .set_title("Install a lyric plugin")
            .add_filter("WebAssembly lyric effects", &["wat", "wasm"])
            .pick_file();
        std::thread::spawn(move || {
            let request = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => match runtime.block_on(picker) {
                    Some(file) => Request::Install(file.path().to_owned()),
                    None => return,
                },
                Err(err) => Request::Error(err.to_string()),
            };
            let _ = send.send(request);
        });
    }
}

const BUILTIN: &[u8] = include_bytes!("../plugins/beautiful-lyrics.wat");
const STEPS: usize = 512;
#[derive(PartialEq)]
pub(crate) struct Effect {
    samples: Vec<(f32, f32)>,
    pub name: String,
}

impl Effect {
    pub fn sample(&self, delta: f32) -> (f32, f32) {
        self.samples[((delta.clamp(-1., 1.) + 1.) * (STEPS / 2) as f32).round() as usize]
    }
}

fn compile(bytes: &[u8]) -> Result<Effect> {
    let engine = Engine::new(Config::new().consume_fuel(true))?;
    let module = Module::new(&engine, bytes)?;
    let limits = StoreLimitsBuilder::new().memories(0).tables(0).build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|limits| limits);
    store.set_fuel(250_000)?;
    let instance = Instance::new(&mut store, &module, &[])?;
    let hook = instance.get_typed_func::<f32, (f32, f32)>(&mut store, "lyrics_v1")?;
    let mut samples = Vec::with_capacity(STEPS + 1);
    for i in 0..=STEPS {
        let delta = i as f32 / (STEPS / 2) as f32 - 1.;
        let (light, lift) = hook.call(&mut store, delta)?;
        ensure!(
            (0.0..=1.0).contains(&light) && (-0.1..=0.1).contains(&lift),
            "invalid lyric effect"
        );
        samples.push((light, lift));
    }
    Ok(Effect {
        samples,
        name: DEFAULT.into(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_example_compiles_and_lifts_at_the_highlight() {
        let starter = include_str!("../plugins/README.md")
            .split_once("```wat")
            .unwrap()
            .1
            .split_once("```")
            .unwrap()
            .0;
        let sunrise = compile(starter.as_bytes()).unwrap();
        assert_eq!(sunrise.sample(-0.5), (0.25, 0.));
        assert_eq!(sunrise.sample(0.), (1., 0.));
        let effect = compile(include_bytes!("../plugins/examples/Ripple.wat")).unwrap();
        assert_eq!(effect.sample(0.), (0.6, 0.04));
        assert_eq!(effect.sample(-1.), (0.2, 0.));
        assert_eq!(effect.sample(1.), (1., 0.));
    }

    #[test]
    fn standalone_soft_sweep_becomes_a_persistent_style() {
        let dir = std::env::temp_dir().join(format!("spotifast-style-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("Soft Sweep.wat"), SOFT).unwrap();
        fs::write(dir.join(CHOICE), br#""Soft Sweep.wat""#).unwrap();
        let mut worker = Worker::default();
        worker.update(&dir, None);
        assert_eq!(worker.catalog.names, [DEFAULT]);
        assert_eq!(worker.catalog.selected.as_deref(), Some(DEFAULT));
        assert!(worker.catalog.soft);
        assert_eq!(
            worker.catalog.effect.as_ref().unwrap().sample(0.),
            (0.68, 0.)
        );
        worker.update(&dir, Some(Request::SetSoft(false)));
        assert!(worker.catalog.effect.as_ref().unwrap().sample(0.).1 > 0.);
        worker.update(&dir, Some(Request::SetSoft(true)));
        let mut restarted = Worker::default();
        restarted.update(&dir, None);
        assert!(restarted.catalog.soft);
        for file in ["Soft Sweep.wat", CHOICE, STYLE] {
            fs::remove_file(dir.join(file)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn drop_in_is_installed_in_place_and_reloads() {
        let root = std::env::temp_dir().join(format!("spotifast-drop-{}", std::process::id()));
        let dir = root.join("config/plugins");
        let folder = root.join("plugins");
        fs::create_dir_all(&folder).unwrap();
        let mut worker = Worker {
            folders: drop_folders(&root.join("spotifast.exe")),
            ..Default::default()
        };
        worker.update(&dir, None);
        let file = folder.join("Test.wat");
        fs::write(&file, include_bytes!("../plugins/Soft Sweep.wat")).unwrap();
        worker.update(&dir, None);
        assert_eq!(worker.catalog.names, [DEFAULT, "Test.wat"]);
        assert_eq!(worker.catalog.selected.as_deref(), Some(DEFAULT));
        worker.update(&dir, Some(Request::Select(Some("Test.wat".into()))));
        assert_eq!(
            worker.catalog.effect.as_ref().unwrap().sample(0.),
            (0.68, 0.)
        );
        fs::write(&file, BUILTIN).unwrap();
        worker.update(&dir, None);
        assert!(worker.catalog.effect.as_ref().unwrap().sample(0.).1 > 0.);
        fs::remove_file(file).unwrap();
        worker.update(&dir, None);
        assert!(worker.catalog.effect.is_none());
        assert_eq!(worker.catalog.names, [DEFAULT]);
        fs::remove_file(dir.join(CHOICE)).unwrap();
        for path in [dir, root.join("config"), folder, root] {
            fs::remove_dir(path).unwrap();
        }
    }

    #[test]
    fn manager_installs_switches_reloads_and_remembers_disabled_state() {
        let root = std::env::temp_dir().join(format!("spotifast-manager-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let dir = root.join("plugins");
        let file = root.join("lyrics.wat");
        let mut manager = Worker::default();
        let custom = include_bytes!("../plugins/Soft Sweep.wat");
        fs::write(&file, b"bad module").unwrap();
        assert!(manager.apply(&dir, Request::Install(file.clone())).is_err());
        assert!(!dir.join("lyrics.wat").exists());
        fs::write(&file, custom).unwrap();
        manager.update(&dir, Some(Request::Install(file.clone())));
        assert_eq!(manager.catalog.names, [DEFAULT, "lyrics.wat"]);
        assert_eq!(manager.catalog.selected.as_deref(), Some(DEFAULT));
        manager.update(&dir, Some(Request::Select(Some("lyrics.wat".into()))));
        assert_eq!(
            manager.catalog.effect.as_ref().unwrap().sample(0.),
            (0.68, 0.)
        );
        let mut restarted = Worker::default();
        restarted.update(&dir, None);
        assert_eq!(restarted.catalog.selected.as_deref(), Some("lyrics.wat"));
        fs::write(&file, BUILTIN).unwrap();
        assert!(
            restarted
                .apply(&dir, Request::Install(file.clone()))
                .is_err()
        );
        assert_eq!(fs::read(dir.join("lyrics.wat")).unwrap(), custom);
        fs::write(dir.join("lyrics.wat"), BUILTIN).unwrap();
        restarted.update(&dir, Some(Request::Reload));
        assert_eq!(restarted.catalog.effect.as_ref().unwrap().sample(1.).0, 1.);
        fs::write(dir.join("broken.wat"), b"invalid").unwrap();
        restarted.update(&dir, Some(Request::Select(Some("broken.wat".into()))));
        assert_eq!(restarted.catalog.selected.as_deref(), Some("lyrics.wat"));
        assert!(restarted.catalog.effect.is_some());
        restarted.update(&dir, Some(Request::Select(None)));
        manager.update(&dir, None);
        assert!(manager.catalog.effect.is_none());
        assert!(manager.catalog.selected.is_none());
        manager.update(&dir, Some(Request::Select(Some(DEFAULT.into()))));
        assert_eq!(manager.catalog.effect.as_ref().unwrap().name, DEFAULT);
        fs::write(dir.join("lyrics.off"), b"").unwrap();
        manager.update(&dir, None);
        assert!(manager.catalog.locked && manager.catalog.effect.is_none());
        for name in [CHOICE, "lyrics.off", "broken.wat", "lyrics.wat"] {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn manager_accepts_only_local_module_names() {
        assert!(supported("Sunrise.WASM") && supported("Glide.wat"));
        for name in [
            "../test.wat",
            "a/b.wasm",
            "x:alt.wat",
            "bad.exe",
            "active.json",
        ] {
            assert!(!supported(name));
        }
    }

    #[test]
    fn reloads_custom_effect_and_falls_back_on_error() {
        use std::fs;
        let config = std::env::temp_dir().join(format!("spotifast-plugin-{}", std::process::id()));
        let dir = config.join("plugins");
        fs::create_dir_all(&dir).unwrap();
        let plugins = Plugins::default();
        let ctx = egui::Context::default();
        let wait_for = |expected| {
            let start = std::time::Instant::now();
            loop {
                let actual = plugins.lyrics(&config, &ctx).map(|e| e.sample(1.).0);
                if actual == expected {
                    break;
                }
                assert!(
                    start.elapsed().as_secs() < 10,
                    "expected {expected:?}, got {actual:?}"
                );
                std::thread::sleep(Duration::from_millis(25));
            }
        };
        wait_for(Some(1.));
        let path = dir.join("lyrics.wat");
        fs::write(&path, br#"(module (func (export "lyrics_v1") (param f32) (result f32 f32) f32.const 0.5 f32.const 0))"#).unwrap();
        wait_for(Some(0.5));
        fs::write(&path, b"invalid").unwrap();
        wait_for(None);
        fs::remove_file(path).unwrap();
        wait_for(Some(1.));
        drop(plugins);
        fs::remove_dir(dir).unwrap();
        fs::remove_dir(config).unwrap();
    }

    #[test]
    fn beautiful_lyrics_reveals_and_lifts() {
        let effect = compile(BUILTIN).unwrap();
        assert!(effect.sample(-1.).0 < effect.sample(0.).0);
        assert_eq!(effect.sample(1.), (1., 0.));
        assert!(effect.sample(0.).1 > 0.);
    }

    #[test]
    fn rejects_missing_hook_and_runaway_guest() {
        assert!(compile(b"(module)").is_err());
        assert!(compile(br#"(module (func (export "lyrics_v1") (param f32) (result f32 f32) (loop br 0) unreachable))"#).is_err());
    }
}
