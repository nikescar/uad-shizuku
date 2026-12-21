//! Render entry point for the mobile VirusTotal/HybridAnalysis drill-down.
//!
//! Mirrors `dlg_mobile_risk::view_mobile`'s shape: filter row, then a virtualized table, then
//! the dialogs it owns. Filtering is local/synchronous, same as the risk table.

use eframe::egui;
use egui_material3::{MaterialButton, MaterialCheckbox};
use std::collections::HashSet;

use super::components::package_table_mobile::render_scan_table_mobile;
use super::filter_logic::{matches_hybridanalysis_category, matches_virustotal_category};
use super::state::ScanTableState;
use crate::adb::PackageFingerprint;
use crate::dlg_mobile_risk::filter_logic::{matches_text_filter, should_show_package};
use crate::viewmodel::ViewModelState;

#[allow(clippy::too_many_arguments)]
pub fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    vm_state: &ViewModelState,
    local_state: &mut ScanTableState,
    viewmodel: &crate::viewmodel::ViewModel,
    installed_packages: &[PackageFingerprint],
    hybridanalysis_tag_ignorelist: &str,
    unsafe_app_remove: bool,
    expert_app_remove: bool,
    google_play_enabled: bool,
    fdroid_enabled: bool,
    apkmirror_enabled: bool,
    android_package_enabled: bool,
) {
    let Some(category) = local_state.category.clone() else {
        ui.label("No category selected");
        return;
    };

    render_filter_row(ui, local_state);
    ui.add_space(8.0);

    let is_vt = super::is_virustotal(&category);

    let filtered_packages: Vec<&PackageFingerprint> = installed_packages
        .iter()
        .filter(|pkg| {
            let matches_category = if is_vt {
                let vt_status = vm_state
                    .vt_scanner_state
                    .as_ref()
                    .and_then(|state| state.lock().ok())
                    .and_then(|locked| locked.get(&pkg.pkg).cloned());
                matches_virustotal_category(&category, vt_status.as_ref())
            } else {
                let ha_status = vm_state
                    .ha_scanner_state
                    .as_ref()
                    .and_then(|state| state.lock().ok())
                    .and_then(|locked| locked.get(&pkg.pkg).cloned());
                matches_hybridanalysis_category(
                    &category,
                    ha_status.as_ref(),
                    hybridanalysis_tag_ignorelist,
                )
            };

            matches_category
                && should_show_package(
                    pkg,
                    local_state.show_only_enabled,
                    local_state.hide_system_app,
                )
                && matches_text_filter(&local_state.text_filter, pkg, vm_state)
        })
        .collect();

    let package_ids: Vec<String> = filtered_packages.iter().map(|p| p.pkg.clone()).collect();
    let system_packages: HashSet<String> = installed_packages
        .iter()
        .filter(|p| p.flags.contains("SYSTEM"))
        .map(|p| p.pkg.clone())
        .collect();

    let full_metadata = crate::app_metadata_renderer::prepare_app_info_for_display(
        ctx,
        &package_ids,
        &system_packages,
        vm_state,
        viewmodel,
        google_play_enabled,
        fdroid_enabled,
        apkmirror_enabled,
        android_package_enabled,
    );
    let app_metadata: crate::tab_debloat::components::package_table_mobile::AppDisplayData =
        full_metadata
            .iter()
            .map(|(pkg_id, (texture, title, _developer, _version))| {
                (pkg_id.clone(), (texture.clone(), title.clone()))
            })
            .collect();

    egui::ScrollArea::vertical()
        .id_salt("scan_table_mobile_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            render_scan_table_mobile(
                ui,
                &filtered_packages,
                &category,
                vm_state.vt_scanner_state.as_ref(),
                vm_state.ha_scanner_state.as_ref(),
                hybridanalysis_tag_ignorelist,
                vm_state.uad_ng_lists.as_ref(),
                &app_metadata,
                unsafe_app_remove,
                expert_app_remove,
                &mut |pkg_id| {
                    if let Some(idx) = installed_packages.iter().position(|p| p.pkg == pkg_id) {
                        local_state.mobile_info_dialog.open(idx);
                    }
                },
                &mut |pkg_id, is_enabled| {
                    let key = if is_enabled {
                        "disable_clicked_package"
                    } else {
                        "enable_clicked_package"
                    };
                    ctx.data_mut(|data| {
                        data.insert_temp(egui::Id::new(key), pkg_id.to_string());
                    });
                },
                &mut |pkg_id| {
                    if let Some(package) = installed_packages.iter().find(|p| p.pkg == pkg_id) {
                        let is_system = package.flags.contains("SYSTEM");
                        local_state
                            .uninstall_confirm_dialog
                            .open_single(pkg_id.to_string(), is_system);
                    }
                },
            );
        });

    local_state
        .mobile_info_dialog
        .show(ctx, installed_packages, &vm_state.uad_ng_lists, Some(vm_state));

    if local_state.uninstall_confirm_dialog.show(ctx) {
        if let (Some(pkg_id), Some(&is_system)) = (
            local_state
                .uninstall_confirm_dialog
                .packages
                .first()
                .cloned(),
            local_state.uninstall_confirm_dialog.is_system.first(),
        ) {
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::new("uninstall_clicked_package"), pkg_id);
                data.insert_temp(egui::Id::new("uninstall_clicked_is_system"), is_system);
            });
        }
    }
}

fn render_filter_row(ui: &mut egui::Ui, local_state: &mut ScanTableState) {
    ui.horizontal_wrapped(|ui| {
        ui.add(MaterialCheckbox::new(&mut local_state.show_only_enabled, "Show only enabled"));
        ui.add_space(10.0);
        ui.add(MaterialCheckbox::new(&mut local_state.hide_system_app, "Hide system apps"));
        ui.add_space(10.0);
        ui.label("Filter:");
        let response = ui.add(
            egui::TextEdit::singleline(&mut local_state.text_filter)
                .hint_text("Search...")
                .desired_width(200.0),
        );
        #[cfg(target_os = "android")]
        {
            if response.gained_focus() {
                let _ = crate::android_inputmethod::show_soft_input();
            }
            if response.lost_focus() {
                let _ = crate::android_inputmethod::hide_soft_input();
            }
        }
        crate::clipboard_popup::show_clipboard_popup(ui, &response, &mut local_state.text_filter);
        if !local_state.text_filter.is_empty() && ui.add(MaterialButton::text("X")).clicked() {
            local_state.text_filter.clear();
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_view_mobile_module_compiles() {
        assert!(true);
    }
}
