//! UI layer: windows, tabs, dialogs, and shared UI utilities.
//! Re-exports flat `dlg_*` / `tab_*` modules under a structured namespace.
//! Old paths (`crate::dlg_settings::*`) remain valid during migration.

pub mod dialogs {
    pub mod about {
        pub use crate::dlg_about::*;
    }
    pub mod about_stt {
        pub use crate::dlg_about_stt::*;
    }
    pub mod adb_install {
        pub use crate::dlg_adb_install::*;
    }
    pub mod adb_install_stt {
        pub use crate::dlg_adb_install_stt::*;
    }
    pub mod dashcounter_details {
        pub use crate::dlg_dashcounter_details::*;
    }
    pub mod dashcounter_details_stt {
        pub use crate::dlg_dashcounter_details_stt::*;
    }
    pub mod mobile_list {
        pub use crate::dlg_mobile_list::*;
    }
    pub mod mobile_list_stt {
        pub use crate::dlg_mobile_list_stt::*;
    }
    pub mod mobile_risk {
        pub use crate::dlg_mobile_risk::*;
    }
    pub mod mobile_scan {
        pub use crate::dlg_mobile_scan::*;
    }
    pub mod package_details {
        pub use crate::dlg_package_details::*;
    }
    pub mod package_details_stt {
        pub use crate::dlg_package_details_stt::*;
    }
    pub mod package_info_mobile {
        pub use crate::dlg_package_info_mobile::*;
    }
    pub mod package_info_mobile_stt {
        pub use crate::dlg_package_info_mobile_stt::*;
    }
    pub mod settings {
        pub use crate::dlg_settings::*;
    }
    pub mod settings_stt {
        pub use crate::dlg_settings_stt::*;
    }
    pub mod uninstall_confirm {
        pub use crate::dlg_uninstall_confirm::*;
    }
    pub mod uninstall_confirm_stt {
        pub use crate::dlg_uninstall_confirm_stt::*;
    }
    pub mod update {
        pub use crate::dlg_update::*;
    }
    pub mod update_stt {
        pub use crate::dlg_update_stt::*;
    }

}

pub mod tabs {
    pub mod apps {
        pub use crate::tab_apps_control::*;
    }
    pub mod apps_stt {
        pub use crate::tab_apps_control_stt::*;
    }
    pub mod common {
        pub use crate::tab_common::*;
    }
    pub mod debloat {
        pub use crate::tab_debloat::*;
    }
    pub mod scan {
        pub use crate::tab_scan_control::*;
    }
    pub mod scan_stt {
        pub use crate::tab_scan_control_stt::*;
    }
    pub mod usage {
        pub use crate::tab_usage_control::*;
    }
    pub mod usage_stt {
        pub use crate::tab_usage_control_stt::*;
    }
}

pub mod app {
    pub use crate::uad_shizuku_app::*;
}
pub mod app_stt {
    pub use crate::uad_shizuku_app_stt::*;
}
pub mod clipboard_popup {
    pub use crate::clipboard_popup::*;
}
pub mod app_metadata_renderer {
    pub use crate::app_metadata_renderer::*;
}
pub mod app_operations_queue {
    pub use crate::app_operations_queue::*;
}
pub mod app_operations_queue_stt {
    pub use crate::app_operations_queue_stt::*;
}
