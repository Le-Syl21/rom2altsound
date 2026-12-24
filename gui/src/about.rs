//! The "About" window: the project, its community, and its updates.
//!
//! A newer release is looked up once, when the window opens, and offered. It is never
//! installed without a click.

use app_update::{App, Release, State, Updater};
use eframe::egui::{self, RichText};

use crate::i18n::Texts;

const PROJECT: &str = env!("CARGO_PKG_REPOSITORY");
/// Opens the #rom2altsound channel.
const DISCORD: &str = "https://discord.gg/g9mDtx9yX5";

pub struct About {
    updater: Updater,
    open: bool,
    /// The new version was started, once: the result.
    restarted: Option<Result<(), String>>,
}

impl About {
    /// Starts looking for a newer release.
    pub fn new(ctx: &egui::Context) -> Self {
        let file = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => "macos-arm64.zip".to_owned(),
            ("macos", arch) => format!("macos-{arch}.zip"),
            ("windows", arch) => format!("windows-{arch}.zip"),
            (os, arch) => format!("{os}-{arch}.tar.gz"),
        };
        let app = App::new("Le-Syl21/rom2altsound", env!("CARGO_PKG_VERSION"))
            .asset(format!("rom2altsound-gui-{file}"))
            .binary("rom2altsound-gui");
        let ctx = ctx.clone();
        let updater = Updater::new(app, move || ctx.request_repaint());
        updater.check();
        Self {
            updater,
            open: false,
            restarted: None,
        }
    }

    /// The way in: "About", or the newer version when there is one.
    pub fn link(&mut self, ui: &mut egui::Ui, t: &Texts) {
        let clicked = match self.updater.state().release() {
            Some(release) => ui.button(t.update_out.replace("{version}", &release.version)),
            None => ui.link(RichText::new(t.about).small()),
        }
        .clicked();
        self.open |= clicked;
    }

    /// Draws the window when it is open. While `busy`, ROMs are being extracted by copies
    /// of this program: it is not replaced under them.
    pub fn show(&mut self, ctx: &egui::Context, t: &Texts, busy: bool) {
        // The extractions are run by copies of this program: once replaced, it makes way
        // for the new version at once instead of starting copies of another version.
        if matches!(self.updater.state(), State::Installed(_)) && self.restarted.is_none() {
            let result = self.updater.restart().map_err(|e| e.to_string());
            if result.is_ok() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            self.restarted = Some(result);
        }
        if !self.open {
            return;
        }
        let modal = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new("rom2altsound").size(18.0).strong());
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    env!("CARGO_PKG_VERSION"),
                    env!("CARGO_PKG_LICENSE")
                ))
                .small()
                .weak(),
            );
            ui.add_space(8.0);
            ui.hyperlink_to(t.about_project, PROJECT);
            ui.hyperlink_to(t.about_discord, DISCORD);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            self.update(ui, t, busy);
            ui.add_space(12.0);
            if ui.button(t.close).clicked() {
                self.open = false;
            }
        });
        if modal.should_close() {
            self.open = false;
        }
    }

    fn update(&self, ui: &mut egui::Ui, t: &Texts, busy: bool) {
        let with_version = |text: &str, r: &Release| text.replace("{version}", &r.version);
        match self.updater.state() {
            State::Idle | State::Checking => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.update_checking);
                });
            }
            State::UpToDate => {
                ui.label(t.update_none);
            }
            State::CheckFailed(error) => {
                ui.label(t.update_check_failed).on_hover_text(error);
                if ui.button(t.update_check).clicked() {
                    self.updater.check();
                }
            }
            State::Available(release) => {
                ui.label(RichText::new(with_version(t.update_out, &release)).strong());
                self.offer(ui, t, &release, busy);
            }
            State::Downloading(release, share) => {
                ui.label(with_version(t.update_downloading, &release));
                let bar = egui::ProgressBar::new(share.unwrap_or(0.0));
                ui.add(match share {
                    Some(_) => bar.show_percentage(),
                    None => bar.animate(true),
                });
            }
            State::Installing(release) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(with_version(t.update_installing, &release));
                });
            }
            State::Installed(release) => {
                let label = ui.label(with_version(t.update_installed, &release));
                if let Some(Err(e)) = &self.restarted {
                    label.on_hover_text(e);
                }
            }
            State::InstallFailed(release, error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("{} {error}", t.update_failed),
                );
                self.offer(ui, t, &release, busy);
            }
        }
    }

    /// Install it here, or get it from its page when that cannot work (a folder of the
    /// administrator, no file for this system).
    fn offer(&self, ui: &mut egui::Ui, t: &Texts, release: &Release, busy: bool) {
        ui.horizontal_wrapped(|ui| {
            if release.installable {
                let button = ui.add_enabled(!busy, egui::Button::new(t.update_install));
                if button.on_disabled_hover_text(t.update_busy).clicked() {
                    self.updater.install();
                }
                ui.hyperlink_to(t.update_notes, &release.page);
            } else {
                ui.hyperlink_to(t.update_page, &release.page);
            }
        });
    }
}
