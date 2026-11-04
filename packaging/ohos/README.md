# PdfCraft for OpenHarmony / HarmonyOS NEXT

This directory packages the native Rust PdfCraft workbench (`pdfcraft-ui-egui` + `pdfcraft-engine`
on `eframe` / `winit`) as an OpenHarmony Stage-mode `EntryAbility` (`libpdfcraft_ohos.so`).

## Architecture

- **`apps/pdfcraft-ohos`**: thin `cdylib` crate that expands `#[openharmony_ability_derive::ability]`
  and delegates to `pdfcraft::start(app)`.
- **`apps/pdfcraft` (`src/ohos/`)**: OpenHarmony Ability host (`eframe::NativeOptions::openharmony_app`),
  HiLog + rotating file logger, persistent `FileShare` URI grants (`file-grants.json`),
  non-blocking `DocumentViewPicker` integration (`ohos_rfd`), system pasteboard bridge, and `Want`
  file-open routing.
- **`packaging/ohos/`**:
  - `build-rust.sh` — cross-compiles `libpdfcraft_ohos.so` for `aarch64-unknown-linux-ohos` using
    the OpenHarmony NDK LLVM toolchain and stages `libpdfcraft_ohos.so` + `libc++_shared.so`.
  - `build-hap.sh` — stages the DevEco Studio / Hvigor project under `target/ohos-stage`, copies
    the app icon from `assets/app-icon/`, applies `files-save.patch` to `@ohos-rs/ability-plugin-files`,
    and prepares the HAP build.

## Building

```bash
# 1. Cross-compile the Rust CDYLIB (aarch64-unknown-linux-ohos)
./packaging/ohos/build-rust.sh

# 2. Stage the DevEco Studio project (and optionally build with hvigorw)
./packaging/ohos/build-hap.sh
```

### Embedding through Cargo Git dependencies

Independent hosts may use `pdfcraft-ui-egui::Branding` to provide their own name,
PNG icon and attribution. Set `PdfCraftApp::branding` before the first frame; the
window title, home screen and About dialog use the host identity while the
Contributors and Models tabs retain upstream credit. Modified distributions must
enable the UI crate's `unbranded` feature so restricted ArtCraft SVG marks are
excluded from the binary, even when the original About path is unreachable.

The workspace's PDF dependencies point to immutable Git revision `93359de04dae77f3402adc397a16b629e7b76386`
of this repository, where the patched packages already maintained under `vendor/`
explicitly link to their patched siblings. Cargo ignores a dependency workspace's
top-level `[patch]` table. Keeping the complete PDF chain on that fixed remote
revision preserves its renderer and parser fixes without requiring a consumer to
vendor source or globally replace another editor's different PDF stack.

The foundation revision is separate from the host API revision: it records the
sibling links first, so direct workspace dependencies can use a fixed remote
source instead of local paths. This also keeps normal workspace formatting from
recursing into third-party source trees. All nine patched PDF packages resolve
from that Git source when the editor is consumed by another workspace.
