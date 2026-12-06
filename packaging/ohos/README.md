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

PdfCraft's `lopdf` dependency points to `vendor/lopdf` within its Git checkout.
The same copy serves the renderer and xtask. The vendored `vello_cpu` 0.0.8
depends on its sibling `vello_common`.

Cargo reads registry patches from the **consumer workspace root**. At craft-libs
revision `9888a585552d872ec94734daf064f96a0a25c41e`, the shared `craft-pdf`
renderer and several of its backends request their dependencies from the registry.
An embedding workspace must align its root patches for `hayro`, `hayro-interpret`,
`hayro-syntax`, `hayro-jbig2`, `hayro-cmap`, `hayro-postscript`,
`linesweeper` and (for writers) `krilla` with that revision. Set its
`vello_cpu` and `vello_common` patches to the same PdfCraft Git revision as
`pdfcraft-engine`. Other parts of the UI also use registry Vello 0.2.

For OpenHarmony, use the root manifest's richerfu egui-family and winit patches
in the host workspace so its framework types match the workbench. Run
`cargo tree --target aarch64-unknown-linux-ohos -p pagrune-ability -e normal`
after updating the pins to verify the resolved sources.
