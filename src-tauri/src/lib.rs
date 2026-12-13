use tauri::webview::PageLoadEvent;
use tauri::Manager;
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_opener::OpenerExt;

mod commands;
mod git;

fn external_navigation_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("external-navigation")
        .on_navigation(|webview, url| {
            let is_internal_host = matches!(
                url.host_str(),
                Some("localhost") | Some("127.0.0.1") | Some("tauri.localhost") | Some("::1")
            );

            let is_internal = url.scheme() == "tauri" || is_internal_host;

            if is_internal {
                return true;
            }

            let is_external_link = matches!(url.scheme(), "http" | "https" | "mailto" | "tel");

            if is_external_link {
                log::info!("opening external link in system browser: {}", url);
                let _ = webview.opener().open_url(url.as_str(), None::<&str>);
                return false;
            }

            true
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    // Une seule instance : la seconde passe la main puis se ferme, et la fenêtre
    // existante revient au premier plan. Doit être enregistré en premier.
    builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }));

    // Uniquement en développement : le bridge MCP est non authentifié et ne doit
    // jamais être embarqué dans une build de production.
    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(
            tauri_plugin_mcp_bridge::Builder::new()
                .bind_address("127.0.0.1")
                .build(),
        );
    }

    builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                    Target::new(TargetKind::Webview),
                ])
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(external_navigation_plugin())
        .invoke_handler(tauri::generate_handler![
            commands::localize_status,
            commands::localize_config,
            commands::localize_init,
            commands::localize_update_config,
            commands::localize_index,
            commands::localize_scan,
            commands::localize_validate,
            commands::localize_preview,
            commands::localize_apply,
            commands::localize_rollback,
            commands::localize_codemod_preview,
            commands::localize_codemod_apply,
            commands::localize_profile,
            commands::localize_profile_refresh,
            commands::localize_profile_save,
            commands::localize_glossary,
            commands::localize_glossary_add,
            commands::localize_glossary_remove,
            commands::localize_providers,
            commands::localize_provider_save,
            commands::localize_provider_delete,
            commands::localize_provider_test,
            commands::localize_translation_prompt,
            commands::localize_translate,
            commands::localize_translate_batch,
            commands::localize_destination,
        ])
        .on_page_load(|webview, payload| {
            if webview.label() == "main" && matches!(payload.event(), PageLoadEvent::Finished) {
                log::info!("main webview finished loading");
                let _ = webview.window().show();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
