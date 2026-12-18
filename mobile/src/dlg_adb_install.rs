pub use crate::dlg_adb_install_stt::*;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog::DialogCloseReason, FullScreenDialog, MaterialButton};

impl DlgAdbInstall {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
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

        let os = std::env::consts::OS;

        #[cfg(target_os = "android")]
        let title = tr!("install-dlg-shizuku-title");

        #[cfg(not(target_os = "android"))]
        let title = tr!("install-dlg-adb-title");

        let mut open = self.open;
        let response = FullScreenDialog::new(egui::Id::new("adb_install_window"), title, &mut open)
            .action(tr!("install-dlg-retry"))
            .show(ctx, |ui, _open| {
                let max_height = ui.available_height() - 50.0;

                egui::ScrollArea::both()
                    .id_salt("adb_install_scroll")
                    .max_height(max_height)
                    .show(ui, |ui| {
                        #[cfg(target_os = "android")]
                        {
                            ui.label(tr!("install-dlg-platform-android"));
                            ui.add_space(8.0);
                            ui.label(tr!("install-dlg-shizuku-required"));
                            ui.add_space(16.0);

                            ui.label(tr!("install-dlg-follow-steps"));
                            ui.add_space(8.0);

                            ui.label(tr!("install-dlg-step1"));
                            ui.add_space(4.0);

                            if ui.add(MaterialButton::filled(tr!("install-dlg-open-play-store"))).clicked() {
                                crate::android_activity::open_android_vending(
                                    "moe.shizuku.privileged.api",
                                );
                            }

                            ui.add_space(8.0);
                            ui.add(egui::Label::new(tr!("install-dlg-step2")).wrap());
                            ui.add_space(4.0);
                            if ui.add(MaterialButton::filled(tr!("install-dlg-open-build-number"))).clicked() {
                                crate::android_activity::open_build_number_settings();
                            }
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(tr!("install-dlg-step3")).wrap());
                            ui.add_space(4.0);
                            if ui.add(MaterialButton::filled(tr!("install-dlg-open-shizuku"))).clicked() {
                                crate::android_activity::open_shizuku_app();
                            }
                            ui.add_space(8.0);
                            ui.label(tr!("install-dlg-separator"));
                            ui.add_space(8.0);
                            ui.add(egui::Label::new(tr!("install-dlg-step4")).wrap());
                            ui.add_space(4.0);
                            if ui.add(MaterialButton::filled(tr!("install-dlg-open-shizuku"))).clicked() {
                                crate::android_activity::open_shizuku_app();
                            }
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(tr!("install-dlg-step5")).wrap());
                            ui.add_space(16.0);

                            ui.label(tr!("install-dlg-detailed-instructions"));
                            ui.add_space(8.0);

                            let guide_url = tr!("install-dlg-guide-url");
                            if ui.add(MaterialButton::filled_tonal(tr!("install-dlg-guide"))).clicked() {
                                if let Err(e) = webbrowser::open(&guide_url) {
                                    log::error!("Failed to open installation guide URL: {}", e);
                                }
                            }
                        }

                        #[cfg(not(target_os = "android"))]
                        {
                            let platform_name = match os {
                                "windows" => "Windows",
                                "macos" => "macOS",
                                "linux" => "Linux",
                                _ => os,
                            };

                            ui.label(format!("Detected platform: {}", platform_name));
                            ui.add_space(8.0);
                            ui.add(egui::Label::new(tr!("install-dlg-adb-not-found")).wrap());
                            ui.add_space(16.0);

                            ui.label(tr!("install-dlg-follow-guide"));
                            ui.add_space(8.0);

                            let guide_url = tr!("install-dlg-guide-url");
                            if ui.add(MaterialButton::filled_tonal(tr!("install-dlg-guide"))).clicked() {
                                if let Err(e) = webbrowser::open(&guide_url) {
                                    log::error!("Failed to open installation guide URL: {}", e);
                                }
                            }
                        }
                    });

            });

        if matches!(response.close_reason, Some(DialogCloseReason::Action(0))) {
            self.retry_requested = true;
        }
        self.open = open;

        // Check if requirements became available
        #[cfg(target_os = "android")]
        {
            use crate::android_shizuku;
            if android_shizuku::shizuku_is_available() {
                log::info!("[dlg_adb_install] Shizuku detected, closing installation dialog");
                self.close();
            }
        }

        #[cfg(not(target_os = "android"))]
        {
            if which::which("adb").is_ok() {
                log::info!("[dlg_adb_install] ADB detected, closing installation dialog");
                self.close();
            }
        }
    }
}
