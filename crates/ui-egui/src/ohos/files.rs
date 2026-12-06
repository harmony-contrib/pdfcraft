use craft::host::{FileError, Files, PickId, PickKind, PickRequest, Picked, Wake, WriteIntent};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OhosDialogKind {
    OpenFile,
    OpenFiles,
    PickFolder,
    SaveFile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OhosDialogRequest {
    pub kind: OhosDialogKind,
    pub title: Option<String>,
    pub filters: Vec<(String, Vec<String>)>,
    pub file_name: Option<String>,
    pub directory: Option<PathBuf>,
}

pub type OhosDialogHandler = Arc<dyn Fn(OhosDialogRequest) -> Vec<PathBuf> + Send + Sync>;
static HANDLER: Mutex<Option<OhosDialogHandler>> = Mutex::new(None);

pub fn set_ohos_dialog_handler(handler: OhosDialogHandler) {
    *HANDLER.lock().unwrap_or_else(PoisonError::into_inner) = Some(handler);
}

#[derive(Default)]
struct State {
    next: u64,
    answers: HashMap<PickId, Option<Picked>>,
    folders: HashMap<String, PathBuf>,
}

struct Job {
    id: PickId,
    request: PickRequest,
    bytes: Option<Vec<u8>>,
}

pub(crate) struct AbilityFiles {
    state: Arc<Mutex<State>>,
    queue: mpsc::Sender<Job>,
}

impl AbilityFiles {
    pub fn new(wake: Wake) -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let shared = Arc::clone(&state);
        let (queue, jobs) = mpsc::channel::<Job>();
        // One worker owns the platform panel. A closed queue turns subsequent requests into errors.
        if let Err(e) = std::thread::Builder::new().name("pdfcraft-picker".into()).spawn(move || {
            for job in jobs {
                let Job { id, request, bytes } = job;
                let directory = {
                    let state = shared.lock().unwrap_or_else(PoisonError::into_inner);
                    if !state.answers.contains_key(&id) {
                        continue;
                    }
                    request.directory.or_else(|| state.folders.get(&request.purpose).cloned()).or(request.default_directory)
                };
                let kind = match request.kind {
                    PickKind::Open => OhosDialogKind::OpenFile,
                    PickKind::OpenMany => OhosDialogKind::OpenFiles,
                    PickKind::Folder => OhosDialogKind::PickFolder,
                    PickKind::Save => OhosDialogKind::SaveFile,
                };
                let dialog = OhosDialogRequest {
                    kind,
                    title: request.title,
                    file_name: request.file_name,
                    directory,
                    filters: request.filters.into_iter().map(|f| (f.name, f.extensions)).collect(),
                };
                let handler = HANDLER.lock().unwrap_or_else(PoisonError::into_inner).clone();
                let picked = match handler {
                    None => Picked::Unavailable("No OpenHarmony file dialog handler was installed".into()),
                    Some(f) => match pdfcraft_engine::guard(|| f(dialog)) {
                        Err(e) => Picked::Unavailable(e),
                        Ok(paths) if paths.is_empty() => Picked::Cancelled,
                        Ok(paths) => Picked::Paths(paths),
                    },
                };
                if !shared.lock().unwrap_or_else(PoisonError::into_inner).answers.contains_key(&id) {
                    continue;
                }
                let mut result = picked;
                if let Some(path) = result.first_path() {
                    let folder = if kind == OhosDialogKind::PickFolder { Some(path.as_path()) } else { path.parent() };
                    if let Some(folder) = folder {
                        shared.lock().unwrap_or_else(PoisonError::into_inner).folders.insert(request.purpose, folder.to_owned());
                    }
                    if let Some(bytes) = bytes
                        && let Err(e) = craft::atomic::atomic_write(&path, &bytes)
                    {
                        result = Picked::Failed(e.to_string());
                    }
                }
                if let Some(slot) = shared.lock().unwrap_or_else(PoisonError::into_inner).answers.get_mut(&id) {
                    *slot = Some(result);
                }
                wake.wake();
            }
        }) {
            log::warn!("Could not start the OpenHarmony file picker: {e}");
        }
        Self { state, queue }
    }
    fn ask(&self, request: PickRequest, bytes: Option<Vec<u8>>) -> PickId {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.next = state.next.wrapping_add(1);
        let id = PickId(state.next);
        let failed = self.queue.send(Job { id, request, bytes }).is_err();
        state.answers.insert(id, failed.then(|| Picked::Unavailable("OpenHarmony file picker worker is unavailable".into())));
        id
    }
}
impl Files for AbilityFiles {
    fn pick(&self, request: PickRequest) -> PickId {
        self.ask(request, None)
    }
    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        self.ask(request, Some(bytes))
    }
    fn take_answer(&self, id: PickId) -> Option<Picked> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.answers.get(&id)?.as_ref()?;
        state.answers.remove(&id).flatten()
    }
    fn forget(&self, id: PickId) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).answers.remove(&id);
    }
    fn pick_pending(&self) -> bool {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).answers.values().any(Option::is_none)
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(Into::into)
    }
    fn write(&self, path: &Path, bytes: &[u8], _: WriteIntent) -> Result<bool, FileError> {
        craft::atomic::atomic_write(path, bytes)?;
        Ok(false)
    }
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
    fn last_folder(&self, purpose: &str) -> Option<PathBuf> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).folders.get(purpose).cloned()
    }
    fn can_pick(&self) -> bool {
        true
    }
    fn browser_saves(&self) -> bool {
        false
    }
}
