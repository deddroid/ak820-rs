//! The About page: version, what the app does, links, license and credits.

use eframe::egui::{self, RichText, Ui};

use crate::i18n::t;
use crate::{card, title, App};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

impl App {
    pub(crate) fn tab_about(&mut self, ui: &mut Ui) {
        title(
            ui,
            t("About", "Informazioni"),
            t(
                "Configures the AJAZZ AK820 Pro and AK820 keyboards without the official software.",
                "Configura le tastiere AJAZZ AK820 Pro e AK820 senza il software ufficiale.",
            ),
        );
        card(ui, env!("CARGO_PKG_NAME"), |ui| {
            egui::Grid::new("about").num_columns(2).spacing([24.0, 12.0]).show(ui, |ui| {
                ui.label(t("Version", "Versione"));
                ui.label(RichText::new(env!("CARGO_PKG_VERSION")).monospace());
                ui.end_row();

                ui.label(t("License", "Licenza"));
                ui.label(env!("CARGO_PKG_LICENSE"));
                ui.end_row();

                let issues = format!("{REPOSITORY}/issues/new");
                self.link_row(
                    ui,
                    t("GitHub page", "Pagina GitHub"),
                    REPOSITORY.trim_start_matches("https://"),
                    REPOSITORY,
                );
                self.link_row(
                    ui,
                    t("Report a problem", "Segnala un problema"),
                    t("Open an issue", "Apri una segnalazione"),
                    &issues,
                );

                ui.label(t("Credits", "Crediti"));
                ui.vertical(|ui| {
                    ui.label("deddroid · Claude (Anthropic)");
                    ui.label(
                        RichText::new(t("AK820 (non-Pro) support: koloved", "Supporto alla AK820 (non Pro): koloved"))
                            .weak(),
                    );
                });
                ui.end_row();

                let credits = t("#credits", "/blob/HEAD/README.it.md#crediti");
                self.link_row(
                    ui,
                    t("Protocol", "Protocollo"),
                    t("Reference projects in the README", "Progetti di riferimento nel README"),
                    &format!("{REPOSITORY}{credits}"),
                );
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new(t(
                "Not affiliated with or endorsed by AJAZZ. AJAZZ and AK820 are trademarks of their respective owners.",
                "Progetto non affiliato né approvato da AJAZZ. AJAZZ e AK820 sono marchi dei rispettivi proprietari.",
            ))
            .small()
            .weak(),
        );
    }

    /// A grid row with a link; an error opening it goes to the log like any other action.
    fn link_row(&mut self, ui: &mut Ui, label: &str, text: &str, url: &str) {
        ui.label(label);
        if ui.link(text).on_hover_text(url).clicked() {
            if let Err(e) = open_url(url) {
                let msg = t("Could not open the link", "Impossibile aprire il link");
                self.log.push((format!("{msg}: {e}"), true));
            }
        }
        ui.end_row();
    }
}

/// Open `url` in the default browser.
fn open_url(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    let opener = "explorer";
    #[cfg(not(windows))]
    let opener = "xdg-open";
    let mut child = std::process::Command::new(opener).arg(url).spawn()?;
    // Reap the opener so it does not linger as a zombie. Its exit code says nothing useful:
    // explorer returns 1 even when the page opened.
    std::thread::spawn(move || child.wait());
    Ok(())
}
