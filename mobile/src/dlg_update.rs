pub use crate::dlg_update_stt::*;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog::DialogCloseReason, FullScreenDialog};

impl DlgUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.do_update = false;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let _s = crate::log_capture::LogScope::enter();

        self.do_update = false;

        let mut open = self.open;
        let response = FullScreenDialog::new(egui::Id::new("update_window"), tr!("update-available-title"), &mut open)
            .action(tr!("update-now"))
            .show(ctx, |ui, _open| {
                let max_height = ui.available_height() - 50.0;

                egui::ScrollArea::both()
                    .id_salt("update_scroll")
                    .max_height(max_height)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(format!(
                                "{} {} → {}",
                                tr!("update-available-message"),
                                self.current_version,
                                self.latest_version
                            ))
                            .wrap(),
                        );

                        ui.add_space(12.0);

                        if !self.release_notes.is_empty() {
                            ui.label(tr!("release-notes"));
                            ui.add_space(4.0);

                            egui::ScrollArea::vertical()
                                .id_salt("update_release_notes_scroll")
                                .max_height(200.0)
                                .show(ui, |ui| {
                                    ui.add(egui::Label::new(&self.release_notes).wrap());
                                });

                            ui.add_space(12.0);
                        }

                        #[cfg(target_os = "android")]
                        ui.add(egui::Label::new(tr!("update-android-instruction")).wrap());

                        #[cfg(target_os = "windows")]
                        ui.add(egui::Label::new(tr!("update-windows-instruction")).wrap());

                        #[cfg(not(any(target_os = "android", target_os = "windows")))]
                        ui.add(egui::Label::new(tr!("update-desktop-instruction")).wrap());
                    });
            });

        if matches!(response.close_reason, Some(DialogCloseReason::Action(0))) {
            self.do_update = true;
        }
        self.open = open;
    }
}
