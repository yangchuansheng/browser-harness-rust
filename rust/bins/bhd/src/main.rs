use bh_daemon::{
    already_running, cleanup_runtime_files, initialize_runtime_files, log_line, serve, stop_remote,
    DaemonConfig,
};
use bh_discovery::resolve_cdp_deny_mode;

#[tokio::main]
async fn main() {
    let name = std::env::var("BU_NAME").unwrap_or_else(|_| "default".to_string());
    let mut config = DaemonConfig::new(name);
    config.remote_browser_id = std::env::var("BU_BROWSER_ID")
        .ok()
        .filter(|value| !value.is_empty());
    config.browser_use_api_key = std::env::var("BROWSER_USE_API_KEY")
        .ok()
        .filter(|value| !value.is_empty());
    let paths = config.paths();
    let deny_env = std::env::var("BH_CDP_DENY").ok();
    config.cdp_deny = match resolve_cdp_deny_mode(&paths, deny_env.as_deref()) {
        Ok(mode) => mode,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    if already_running(&config) {
        eprintln!("daemon already running on {}", paths.sock.display());
        return;
    }

    if let Err(err) = initialize_runtime_files(&config) {
        eprintln!("{err}");
        std::process::exit(1);
    }

    let result = serve(&config).await;
    if let Err(err) = &result {
        log_line(&config, &format!("fatal: {err}"));
    }

    let remote_stop = stop_remote(&config).await;
    match &remote_stop {
        Ok(true) => {
            if let Some(remote_browser_id) = config.remote_browser_id.as_deref() {
                log_line(
                    &config,
                    &format!("stopped remote browser {remote_browser_id}"),
                );
            }
        }
        Ok(false) => {}
        Err(err) => {
            if let Some(remote_browser_id) = config.remote_browser_id.as_deref() {
                log_line(
                    &config,
                    &format!("stop_remote failed ({remote_browser_id}): {err}"),
                );
            } else {
                log_line(&config, &format!("stop_remote failed: {err}"));
            }
        }
    }
    if remote_stop.is_ok() {
        cleanup_runtime_files(&config);
    }

    if let Err(err) = remote_stop {
        eprintln!("{err}");
        std::process::exit(1);
    }
    if let Err(err) = result {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
