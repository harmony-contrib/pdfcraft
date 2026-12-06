//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutAppTab, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The ArtCraft mark, unmodified (AGENTS.md §1.2); the framework draws it through its SVG picture.
#[cfg(not(feature = "unbranded"))]
const MARK: &[u8] = include_bytes!("../../../../docs/brand/artcraft-mark.svg");
/// The ArtCraft wordmark for a light theme.
#[cfg(not(feature = "unbranded"))]
const LOGO: &[u8] = include_bytes!("../../../../docs/brand/artcraft-logo.svg");
/// The ArtCraft wordmark for a dark theme, which the light one would not read on.
#[cfg(not(feature = "unbranded"))]
const LOGO_WHITE: &[u8] = include_bytes!("../../../../docs/brand/artcraft-logo-white.svg");

/// What the About tab shows: PdfCraft's name, blurb and version, the ArtCraft brand, and the community links.
fn info(branding: Option<crate::Branding>) -> AboutInfo {
    if let Some(branding) = branding {
        return AboutInfo::new(
            branding.name,
            tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
            pdfcraft_engine::build_info::version(),
        );
    }
    let info = AboutInfo::new(
        "PdfCraft",
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
        pdfcraft_engine::build_info::version(),
    );
    #[cfg(not(feature = "unbranded"))]
    let info = info
        .mark(craft::ui::patterns::form_dialogs::AboutImage::svg("ArtCraft", MARK))
        .part_of(craft::ui::patterns::form_dialogs::AboutImage::svg("ArtCraft", LOGO).dark(LOGO_WHITE));
    let info = info.built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    if cfg!(feature = "unbranded") {
        return info;
    }
    info.links(pdfcraft_engine::links::LINKS.iter().enumerate().map(|(i, l)| {
        let label = if i == 0 { tl!("Join our Discord") } else { tl!(l.label) };
        AboutLink::new(label.to_string(), l.url).icon(IconId::new(l.icon))
    }))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        let mut dialog = HostedAbout::new(info(self.branding), crate::credits_data::credits());
        let mut tab = tab;
        if let Some(branding) = self.branding {
            // The framework's built-in About tab describes the PDF workbench and takes SVG marks.
            // An embedding Ability supplies its own PNG and attribution separately from those credits.
            dialog = dialog.app_tab(AboutAppTab::new("host", branding.name, move |ui| {
                branding.show_icon(ui, 40.0);
                ui.heading(branding.name);
                ui.label(branding.attribution);
            }));
            if tab == AboutTab::About {
                tab = AboutTab::App(0);
            }
        }
        crate::dialogs::host::open(self, dialog.tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_about_keeps_the_host_title_and_omits_the_suite_brand() {
        let info = super::info(Some(crate::Branding { name: "Host PDF", icon_png: &[], attribution: "A host attribution" }));
        assert_eq!(info.app_name.as_str(), "Host PDF");
        assert!(info.part_of.is_none() && info.links.is_empty());
    }

    #[test]
    #[cfg(not(feature = "unbranded"))]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info(None);
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
