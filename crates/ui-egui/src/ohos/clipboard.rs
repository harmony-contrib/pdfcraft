use crate::Clip;
use craft::platform::clipboard::{BITMAP, ClipboardBackend, ClipboardError, ClipboardImage, Flavor, RGBA8, TEXT};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

type ReadFn = Box<dyn Fn() -> Option<Clip> + Send + Sync>;
type SetImageFn = Box<dyn Fn(usize, usize, &[u8]) -> Result<(), String> + Send + Sync>;

pub struct OhosClipboardHooks {
    pub read: ReadFn,
    pub set_image: SetImageFn,
}

static HOOKS: Mutex<Option<Arc<OhosClipboardHooks>>> = Mutex::new(None);

pub fn set_ohos_clipboard_hooks(hooks: OhosClipboardHooks) {
    *HOOKS.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(hooks));
}

fn hooks() -> Result<Arc<OhosClipboardHooks>, ClipboardError> {
    HOOKS.lock().unwrap_or_else(PoisonError::into_inner).clone().ok_or(ClipboardError::Unavailable)
}

fn image(clip: Clip, limit: u64) -> Result<Option<ClipboardImage>, ClipboardError> {
    let Clip::Image { width, height, rgba } = clip else { return Ok(None) };
    if rgba.len() as u64 > limit {
        return Err(ClipboardError::TooLarge { limit });
    }
    if width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(rgba.len()) || width == 0 || height == 0 {
        return Err(ClipboardError::BadImage);
    }
    Ok(Some(ClipboardImage {
        width: width.try_into().map_err(|_| ClipboardError::BadImage)?,
        height: height.try_into().map_err(|_| ClipboardError::BadImage)?,
        rgba,
    }))
}

pub(crate) struct Pasteboard(pub Arc<Mutex<egui::Context>>);

impl ClipboardBackend for Pasteboard {
    fn write(&mut self, flavors: &[Flavor]) -> Result<usize, ClipboardError> {
        for (i, flavor) in flavors.iter().enumerate() {
            if let Some(image) = flavor.rgba8_image() {
                (hooks()?.set_image)(image.width as usize, image.height as usize, &image.rgba).map_err(ClipboardError::Other)?;
                return Ok(i);
            }
            if flavor.mime == TEXT {
                self.0.lock().unwrap_or_else(PoisonError::into_inner).copy_text(String::from_utf8_lossy(&flavor.data).into_owned());
                return Ok(i);
            }
        }
        Err(ClipboardError::NoFormat)
    }

    fn read(&mut self, mimes: &[&str], limit: u64) -> Result<Option<Flavor>, ClipboardError> {
        match (hooks()?.read)() {
            Some(Clip::Text(text)) if mimes.contains(&TEXT) => {
                if text.len() as u64 > limit {
                    return Err(ClipboardError::TooLarge { limit });
                }
                Ok(Some(Flavor::new(TEXT, text.into_bytes())))
            }
            Some(clip) if mimes.contains(&BITMAP) || mimes.contains(&RGBA8) => Ok(image(clip, limit)?.map(|i| Flavor::rgba8(&i))),
            _ => Ok(None),
        }
    }

    fn read_image(&mut self, limit: u64) -> Result<Option<ClipboardImage>, ClipboardError> {
        match (hooks()?.read)() {
            Some(clip) => image(clip, limit),
            None => Ok(None),
        }
    }
    fn read_files(&mut self, _: usize) -> Result<Option<Vec<PathBuf>>, ClipboardError> {
        Ok(None)
    }
    fn has(&mut self, mimes: &[&str]) -> bool {
        match hooks().ok().and_then(|hooks| (hooks.read)()) {
            Some(Clip::Text(_)) => mimes.contains(&TEXT),
            Some(Clip::Image { .. }) => mimes.contains(&BITMAP) || mimes.contains(&RGBA8),
            None => false,
        }
    }
}
