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
        .setup(|app| {
            use tauri::Manager;
            storage::init_mobile_dirs(
                app.path().app_data_dir().ok(),
                app.path().app_cache_dir().ok(),
            );
            if let Some(win) = app.get_webview_window("main") {
                #[cfg(desktop)]
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
                    let _ = win.set_icon(icon);
                }
                commands::configure_webview_webrtc(&win);
            }
            Ok(())
        })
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
            commands::load_more_messages,
            commands::send_chat_message,
            commands::fetch_rubika_media,
            commands::save_rubika_file,
            commands::send_rubika_file,
            commands::get_media_cache_size,
            commands::clear_media_cache,
            commands::toggle_reaction,
            commands::edit_chat_message,
            commands::delete_chat_message,
            commands::toggle_chat_pin,
            commands::forward_chat_message,
            commands::set_app_pin,
            commands::verify_app_pin,
            commands::rotate_device_fingerprint,
            commands::export_privacy_report,
            commands::save_preferences,
            commands::save_theme_pref,
            commands::wipe_local_data,
            commands::start_rubika_voice_chat,
            commands::join_rubika_voice_chat,
            commands::set_rubika_voice_chat_state,
            commands::leave_rubika_voice_chat,
            commands::get_rubika_call_logs,
            commands::get_rubika_live_stream,
            commands::open_rubika_web_window,
            commands::get_platform_info,
            commands::set_content_protection,
            commands::set_window_icon_png,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rubika Client");
}
