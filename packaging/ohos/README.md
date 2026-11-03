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
