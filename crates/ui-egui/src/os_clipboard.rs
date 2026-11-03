//! The one way to the operating system's clipboard.
//!
//! The system clipboard is a single process-wide resource: on Windows, two threads that
//! open it at once can corrupt the heap. Every access goes through [`with`], which holds a
//! lock across the whole open, use and close, so parallel callers (test threads, workers)
//! take turns instead of racing.

#[cfg(not(target_env = "ohos"))]
use std::sync::{Mutex, PoisonError};

#[cfg(not(target_env = "ohos"))]
static LOCK: Mutex<()> = Mutex::new(());

/// Opens the system clipboard, runs `f` on it and closes it, with no other thread inside.
#[cfg(not(target_env = "ohos"))]
pub(crate) fn with<T>(f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Result<T, arboard::Error> {
    let _turn = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // Declared after the guard, so it's closed before the lock is released.
    let mut clipboard = arboard::Clipboard::new()?;
    f(&mut clipboard)
}

/// Opens the system clipboard on OpenHarmony, runs `f` on it and closes it.
#[cfg(target_env = "ohos")]
pub(crate) fn with<T>(f: impl FnOnce(&mut ohos::Clipboard) -> Result<T, arboard::Error>) -> Result<T, arboard::Error> {
    let mut clipboard = ohos::Clipboard;
    f(&mut clipboard)
}

/// Nonempty text supersedes the app's cached image, even if another clipboard format also exists.
pub(crate) fn has_text() -> bool {
    with(|cb| cb.get_text()).is_ok_and(|text| !text.is_empty())
}

/// The system clipboard as image paste sees it; text takes precedence over a cached image.
pub(crate) fn for_image_paste() -> Option<crate::create_ui::Clip> {
    if has_text() { Some(crate::create_ui::Clip::Text(String::new())) } else { crate::create_ui::read_clipboard() }
}

#[cfg(target_env = "ohos")]
pub use ohos::{OhosClipboardHooks, set_ohos_clipboard_hooks};

#[cfg(target_env = "ohos")]
mod ohos {
    use std::borrow::Cow;
    use std::path::Path;
    use std::sync::{Mutex, PoisonError};

    use crate::create_ui::Clip;

    type ReadFn = Box<dyn Fn() -> Option<Clip> + Send + Sync>;
    type SetImageFn = Box<dyn Fn(usize, usize, &[u8]) -> Result<(), String> + Send + Sync>;

    /// OpenHarmony system pasteboard bridge hooks.
    pub struct OhosClipboardHooks {
        /// Reads the current system pasteboard contents (image or text).
        pub read: ReadFn,
        /// Writes an RGBA image to the OpenHarmony system pasteboard.
        pub set_image: SetImageFn,
    }

    static HOOKS: Mutex<Option<OhosClipboardHooks>> = Mutex::new(None);

    /// Install the OpenHarmony clipboard hooks.
    pub fn set_ohos_clipboard_hooks(hooks: OhosClipboardHooks) {
        *HOOKS.lock().unwrap_or_else(PoisonError::into_inner) = Some(hooks);
    }

    fn read_clip() -> Option<Clip> {
        let guard = HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
        guard.as_ref().and_then(|hooks| (hooks.read)())
    }

    pub(crate) struct Clipboard;

    pub(crate) struct Set;

    impl Clipboard {
        pub(crate) fn get_text(&mut self) -> Result<String, arboard::Error> {
            match read_clip() {
                Some(Clip::Text(text)) => Ok(text),
                _ => Err(arboard::Error::ContentNotAvailable),
            }
        }

        pub(crate) fn get_image(&mut self) -> Result<arboard::ImageData<'static>, arboard::Error> {
            match read_clip() {
                Some(Clip::Image { width, height, rgba }) => Ok(arboard::ImageData { width, height, bytes: Cow::Owned(rgba) }),
                _ => Err(arboard::Error::ContentNotAvailable),
            }
        }

        pub(crate) fn set_image(&mut self, img: arboard::ImageData<'_>) -> Result<(), arboard::Error> {
            let guard = HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
            let hooks = guard.as_ref().ok_or(arboard::Error::ClipboardNotSupported)?;
            (hooks.set_image)(img.width, img.height, &img.bytes).map_err(|_| arboard::Error::ContentNotAvailable)
        }

        pub(crate) fn set(&mut self) -> Set {
            Set
        }
    }

    impl Set {
        pub(crate) fn file_list(self, _paths: &[impl AsRef<Path>]) -> Result<(), arboard::Error> {
            Ok(())
        }
    }
}
