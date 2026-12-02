mod tray;
mod webview_bridge;

use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_notification::NotificationExt;

#[tauri::command]
fn update_unread_count<R: Runtime>(app: AppHandle<R>, count: u32) {
    tray::update_unread_tooltip(&app, count);
}

#[tauri::command]
fn send_native_notification<R: Runtime>(app: AppHandle<R>, title: String, body: String) {
    let is_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);

    if is_focused {
        return;
    }

    let _ = app
        .notification()
        .builder()
        .title(&title)
        .body(&body)
        .show();
}

fn is_allowed_whatsapp_host(host: Option<&str>) -> bool {
    match host {
        Some(h) => {
            h == "web.whatsapp.com"
                || h.ends_with(".whatsapp.com")
                || h.ends_with(".whatsapp.net")
                || h == "whatsapp.com"
        }
        None => false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::focus_main_window(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .invoke_handler(tauri::generate_handler![
            update_unread_count,
            send_native_notification
        ])
        .setup(|app| {
            tray::setup_tray(app.handle())?;

            let external_url: tauri::Url = webview_bridge::WHATSAPP_URL
                .parse()
                .expect("invalid WhatsApp URL");

            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(external_url))
                .title("WhatsApp Linux")
                .inner_size(1100.0, 760.0)
                .min_inner_size(720.0, 520.0)
                .user_agent(webview_bridge::LINUX_USER_AGENT)
                .initialization_script(webview_bridge::INIT_SCRIPT)
                .on_navigation(|url| {
                    if url.scheme() == "http" || url.scheme() == "https" {
                        if is_allowed_whatsapp_host(url.host_str()) {
                            return true;
                        }
                        #[cfg(target_os = "linux")]
                        let _ = std::process::Command::new("xdg-open")
                            .arg(url.as_str())
                            .spawn();
                        return false;
                    }
                    true
                })
                .build()?;

            let start_minimized = std::env::args().any(|arg| arg == "--minimized");
            if start_minimized {
                let _ = window.hide();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running client-wp");
}
