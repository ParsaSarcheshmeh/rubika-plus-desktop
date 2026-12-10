mod commands;
mod privacy;
mod rubika_client;
mod rubika_crypto;
mod storage;

use commands::AppState;
use privacy::PrivacyFirewall;
use rubika_client::RubikaEngine;
use std::sync::Arc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let firewall = Arc::new(PrivacyFirewall::new());
    firewall.record_telemetry_probe("www.googletagmanager.com", "Analytics stripped from shell");
    firewall.record_telemetry_probe("fetch.adivery.com", "Ad SDK host blocked");
    firewall.record_telemetry_probe("seenChats", "Ghost Mode read-receipt suppression ready");

    let session = storage::load_session();
    let engine = Arc::new(RubikaEngine::new(firewall, session));

    tauri::Builder::default()
        .manage(AppState { engine })
        .invoke_handler(tauri::generate_handler![
            commands::get_session_info,
            commands::get_privacy_snapshot,
            commands::set_privacy_options,
            commands::test_telemetry_block,
            commands::send_phone_code,
            commands::sign_in_code,
            commands::enter_preview_mode,
            commands::get_dialogs,
            commands::get_chat_messages,
            commands::send_chat_message,
            commands::toggle_reaction,
            commands::edit_chat_message,
            commands::delete_chat_message,
            commands::toggle_chat_pin,
            commands::forward_chat_message,
            commands::save_preferences,
            commands::save_theme_pref,
            commands::wipe_local_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rubika Client");
}
