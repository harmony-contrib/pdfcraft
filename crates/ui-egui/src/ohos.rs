//! Platform services supplied by the enclosing OpenHarmony Ability.
mod clipboard;
mod files;

pub(crate) use clipboard::Pasteboard;
pub use clipboard::{OhosClipboardHooks, set_ohos_clipboard_hooks};
pub(crate) use files::AbilityFiles;
pub use files::{OhosDialogHandler, OhosDialogKind, OhosDialogRequest, set_ohos_dialog_handler};

use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OsEvent {
    Open(Vec<String>),
    Quit,
}

type DragPointer = dyn Fn(&egui::Context) -> Option<egui::Pos2> + Send + Sync;
static DRAG_POINTER: Mutex<Option<Arc<DragPointer>>> = Mutex::new(None);

pub fn set_ohos_drag_pointer(pointer: impl Fn(&egui::Context) -> Option<egui::Pos2> + Send + Sync + 'static) {
    *DRAG_POINTER.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(pointer));
}

pub(crate) fn locate_drag(ctx: &egui::Context, raw: &mut egui::RawInput) {
    if raw.hovered_files.is_empty() && raw.dropped_files.is_empty() {
        return;
    }
    let pointer = DRAG_POINTER.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if let Some(pos) = pointer.and_then(|f| f(ctx)).filter(|p| p.is_finite()) {
        raw.events.push(egui::Event::PointerMoved(pos));
    }
}

/// The Ability's private recovery directory.
pub struct RecoveryStore(std::path::PathBuf);

impl RecoveryStore {
    pub fn new(directory: impl Into<std::path::PathBuf>) -> Self {
        Self(directory.into())
    }
}

pub(crate) type ControlConnection = (craft::automation::ControlChannel, craft::automation::server::Listening);

impl crate::PdfCraftApp {
    pub fn restore(&mut self, json: &str) {
        #[derive(serde::Deserialize)]
        struct Saved {
            settings: crate::settings::PdfCraftSettings,
        }
        if let Ok(saved) = serde_json::from_str::<Saved>(json) {
            self.apply_settings(&saved.settings);
        } else {
            self.apply_settings(&crate::settings::import_json(json).0);
        }
    }

    pub fn enable_recovery(&mut self, store: RecoveryStore) {
        match craft::platform::autosave::RecoveryStore::open(store.0) {
            Ok(store) => {
                self.recovered = store.leftovers();
                self.recovery = Some(Arc::new(store));
                self.autosave = craft::platform::autosave::Autosave::new(Some(std::time::Duration::from_secs_f64(crate::AUTOSAVE_SECS)));
            }
            Err(e) => log::warn!("Could not enable autosave: {e}"),
        }
    }

    pub(crate) fn prepare_ability(&mut self, ctx: &egui::Context) {
        if let Some(target) = self.ability_context.take() {
            *target.lock().unwrap_or_else(PoisonError::into_inner) = ctx.clone();
            let spec = craft::ui::InstallSpec::new(craft::host::target::ShellInfo::default(), Arc::new(craft::window::system::SystemWindows));
            let fonts = crate::fonts::ui_fonts(crate::i18n::Lang::from_pref(&self.language));
            match craft::ui::shell::embed::install(ctx, spec, &fonts) {
                Ok(_) | Err(craft::ui::InstallError::AlreadyInstalled) => {}
                Err(error) => log::error!("Could not install the OpenHarmony UI runtime: {error}"),
            }
        }
        if let Some((channel, listening)) = self.ability_control.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.control = Some(channel);
            self.control_server = Some(listening);
            self.ability_control = None;
        }
    }

    pub fn attach_control(&mut self, ctx: &egui::Context) -> crate::control::AbilityClient {
        self.prepare_ability(ctx);
        let (send, recv) = std::sync::mpsc::channel();
        self.ability_control = Some(recv);
        crate::control::AbilityClient { ctx: ctx.clone(), send }
    }
}
