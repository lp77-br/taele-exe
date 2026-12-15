use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const INTRO_HTML: &str = include_str!("../intro.html");
const OFFLINE_HTML: &str = include_str!("../offline.html");

const GAME_HOST_PORT: &str = "taele.online:443";
const GAME_URL: &str = "https://taele.online/";
const INTRO_URL: &str = "intro://localhost/";
const OFFLINE_URL: &str = "offline://localhost/";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const INTRO_DURATION: Duration = Duration::from_secs(6);
const GAME_LOAD_TIMEOUT: Duration = Duration::from_secs(25);
const OFFLINE_RETRY_DELAY: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq)]
enum LoadPhase {
    Intro,
    AwaitingGame,
    Playing,
    Offline,
}

struct LoadState {
    phase: LoadPhase,
    since: Instant,
    attempt: u64,
}

fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn navigate(window: &tauri::WebviewWindow, url: &str) {
    if let Ok(parsed) = url.parse() {
        let _ = window.navigate(parsed);
    }
}

const ANTI_FULLSCREEN_JS: &str = r#"
(function () {
  var noop = function () {};
  function killAuto() {
    try { if (typeof window.autoFull === 'function' && window.autoFull !== noop) window.autoFull = noop; } catch (e) {}
    try { if (typeof window.goFull === 'function' && window.goFull !== noop) window.goFull = noop; } catch (e) {}
  }
  killAuto();
  setInterval(killAuto, 200);
  if (screen.orientation && screen.orientation.lock) {
    screen.orientation.lock = function () { return Promise.resolve(); };
    screen.orientation.unlock = function () {};
  }
  var realRequestFullscreen = Element.prototype.requestFullscreen;
  function guardedRequestFullscreen() {
    var stack = '';
    try { stack = (new Error()).stack || ''; } catch (e) {}
    if (stack.indexOf('autoFull') !== -1 || stack.indexOf('goFull') !== -1) {
      return Promise.reject(new Error('fullscreen automatico bloqueado'));
    }
    return realRequestFullscreen.apply(this, arguments);
  }
  if (realRequestFullscreen) {
    Element.prototype.requestFullscreen = guardedRequestFullscreen;
    Document.prototype.requestFullscreen = guardedRequestFullscreen;
  }
  document.addEventListener('keydown', function (e) {
    if (e.key === 'F11') {
      e.preventDefault();
      if (document.fullscreenElement) {
        var out = document.exitFullscreen();
        if (out && out.catch) out.catch(function () {});
      } else {
        var p = document.documentElement.requestFullscreen();
        if (p && p.catch) p.catch(function () {});
      }
    }
  }, true);
})();
"#;

const EXTERNAL_LINKS_JS: &str = r#"
(function () {
  try {
    function findA(e) {
      var t = e.target;
      return t && t.closest ? t.closest('a[href]') : null;
    }
    function handle(a, e) {
      var href = a.getAttribute('href');
      if (!href) return;
      var url;
      try { url = new URL(href, location.href); } catch (err) { return; }
      if (url.protocol !== 'http:' && url.protocol !== 'https:') return;
      var novo = a.target === '_blank' || e.ctrlKey || e.metaKey || e.shiftKey || e.button === 1;
      if (!novo) return;
      e.preventDefault();
      e.stopPropagation();
      window.open(url.href, '_blank');
    }
    document.addEventListener('click', function (e) {
      var a = findA(e);
      if (a) handle(a, e);
    }, true);
    document.addEventListener('auxclick', function (e) {
      if (e.button !== 1) return;
      var a = findA(e);
      if (a) handle(a, e);
    }, true);
  } catch (err) {}
})();
"#;

fn is_game_url(url: &tauri::Url) -> bool {
    match url.host_str() {
        Some(host) => host == "taele.online" || host.ends_with(".taele.online"),
        None => false,
    }
}

fn is_local_app_url(url: &tauri::Url) -> bool {
    if matches!(url.scheme(), "intro" | "offline" | "tauri" | "ipc" | "asset") {
        return true;
    }
    matches!(
        url.host_str(),
        Some("intro.localhost" | "offline.localhost" | "tauri.localhost" | "asset.localhost")
    )
}

fn open_in_default_browser(url: &tauri::Url) {
    let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
}

const WATERMARK_JS: &str = r#"
(function () {
  if (document.getElementById('lp77-watermark-l')) return;

  var el = document.createElement('div');
  el.id = 'lp77-watermark-l';
  el.textContent = '@LP77.BR';
  el.style.cssText = 'position: fixed; bottom: 8px; left: 8px; font-size: 10px; color: rgba(255,255,255,0.3); cursor: pointer; z-index: 999999; transition: opacity 1s ease;';
  el.addEventListener('click', function (event) {
    event.preventDefault();
    event.stopPropagation();
    try {
      var p = window.__TAURI__ && window.__TAURI__.opener && window.__TAURI__.opener.openUrl('https://www.tiktok.com/@lp77.br');
      if (p && p.catch) p.catch(function () {});
    } catch (e) {}
  });

  function inject() {
    if (document.getElementById('lp77-watermark-l')) return;
    var host = document.body || document.documentElement;
    if (!host) return;
    host.appendChild(el);
    setTimeout(function () {
      el.style.opacity = '0';
      setTimeout(function () { el.remove(); }, 1100);
    }, 5000);
  }

  if (document.body) inject();
  else document.addEventListener('DOMContentLoaded', inject, { once: true });
})();
"#;

fn server_reachable() -> bool {
    let Ok(addrs) = GAME_HOST_PORT.to_socket_addrs() else {
        return false;
    };
    for addr in addrs.take(4) {
        if TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).is_ok() {
            return true;
        }
    }
    false
}

fn html_response(body: &'static str) -> http::Response<Vec<u8>> {
    http::Response::builder()
        .header(http::header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(body.as_bytes().to_vec())
        .expect("cabecalho/HTML estaticos sao validos")
}

fn custom_url(url: &str) -> Option<WebviewUrl> {
    url.parse().ok().map(WebviewUrl::CustomProtocol)
}

const WEBVIEW2_CLIENT_GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
const WEBVIEW2_BOOTSTRAPPER_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
const WEBVIEW2_DOWNLOAD_PAGE: &str = "https://developer.microsoft.com/en-us/microsoft-edge/webview2/";

fn webview2_runtime_version() -> Option<String> {
    let keys = [
        format!(r"HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT_GUID}"),
        format!(r"HKLM\SOFTWARE\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT_GUID}"),
        format!(r"HKCU\SOFTWARE\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT_GUID}"),
    ];
    for key in &keys {
        let Ok(out) = hidden_command("reg")
            .args(["query", key, "/v", "pv"])
            .output()
        else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            if let (Some(name), Some(kind), Some(val)) =
                (parts.next(), parts.next(), parts.next())
            {
                if name == "pv" && kind == "REG_SZ" && !val.is_empty() && val != "0.0.0.0" {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

#[cfg(windows)]
fn message_box(title: &str, text: &str, flags: u32) -> i32 {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *const core::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    let text_w: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let title_w: Vec<u16> = std::ffi::OsStr::new(title)
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe { MessageBoxW(core::ptr::null(), text_w.as_ptr(), title_w.as_ptr(), flags) }
}

fn download_file(url: &str, dest: &std::path::Path) -> bool {
    let dest_s = dest.to_string_lossy().into_owned();
    let via_curl = hidden_command("curl")
        .args(["-L", "--fail", "--silent", "--show-error", "-o", &dest_s, url])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if via_curl && dest.exists() {
        return true;
    }
    hidden_command("powershell")
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!("Invoke-WebRequest -Uri '{url}' -OutFile '{dest_s}' -UseBasicParsing"),
        ])
        .status()
        .map(|s| s.success() && dest.exists())
        .unwrap_or(false)
}

fn ensure_webview2_runtime() -> bool {
    let assume_missing = std::env::var_os("TAELE_WV2_ASSUME_MISSING").is_some();

    if !assume_missing && webview2_runtime_version().is_some() {
        return true;
    }

    if !assume_missing {
        const MB_YESNO: u32 = 0x0000_0004;
        const MB_ICONINFORMATION: u32 = 0x0000_0040;
        let answer = message_box(
            "Taele Online",
            "Para rodar o jogo, este app precisa do componente Microsoft Edge WebView2, que não foi encontrado neste PC.\n\nBaixar e instalar agora? (Download pequeno e oficial, da Microsoft)",
            MB_YESNO | MB_ICONINFORMATION,
        );
        if answer != 6 {
            let _ = tauri_plugin_opener::open_url(WEBVIEW2_DOWNLOAD_PAGE, None::<&str>);
            return false;
        }
    }

    let dest = std::env::temp_dir().join("MicrosoftEdgeWebview2Setup.exe");
    if download_file(WEBVIEW2_BOOTSTRAPPER_URL, &dest) {
        let _ = hidden_command(&dest)
            .args(["/silent", "/install"])
            .status();
    }

    for _ in 0..10 {
        if webview2_runtime_version().is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_secs(1));
    }

    message_box(
        "Taele Online",
        "Não foi possível instalar o Microsoft Edge WebView2 automaticamente.\n\nVou abrir a página oficial de download no seu navegador padrão. Instale o \"Evergreen Bootstrapper\" e abra o Taele novamente.",
        0x0000_0010,
    );
    let _ = tauri_plugin_opener::open_url(WEBVIEW2_DOWNLOAD_PAGE, None::<&str>);
    false
}

fn create_shortcuts() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    let script = r#"
$ws = New-Object -ComObject WScript.Shell
foreach ($folder in @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs", [Environment]::GetFolderPath('Desktop'))) {
  $lnk = Join-Path $folder 'Taele Online.lnk'
  $s = $ws.CreateShortcut($lnk)
  $s.TargetPath = $env:TAELE_EXE
  $s.WorkingDirectory = $env:TAELE_EXE_DIR
  $s.IconLocation = "$env:TAELE_EXE,0"
  $s.Description = 'Taele Online'
  $s.Save()
}
"#;
    let _ = hidden_command("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
        .env("TAELE_EXE", &exe)
        .env("TAELE_EXE_DIR", dir)
        .spawn();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !ensure_webview2_runtime() {
        return;
    }

    tauri::Builder::default()
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .register_uri_scheme_protocol("intro", |_ctx, _request| {
            html_response(INTRO_HTML)
        })
        .register_uri_scheme_protocol("offline", |_ctx, _request| {
            html_response(OFFLINE_HTML)
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let flag_path = data_dir.join(".initialized");
            let count_path = data_dir.join("launch-count");
            let mut launch_count: u64 = std::fs::read_to_string(&count_path)
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            if launch_count == 0 && flag_path.exists() {
                launch_count = 1;
            }
            launch_count += 1;
            let _ = std::fs::write(&count_path, launch_count.to_string());
            if !flag_path.exists() {
                let _ = std::fs::write(&flag_path, b"");
            }
            let show_intro = launch_count == 1 || launch_count % 10 == 0;
            let first_run = launch_count == 1;

            let mut window_config = app
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == "main")
                .cloned()
                .ok_or("janela \"main\" nao encontrada no tauri.conf.json")?;

            if let Ok(Some(monitor)) = app.primary_monitor() {
                let scale = monitor.scale_factor();
                let wa = monitor.work_area();
                let avail_w = (wa.size.width as f64 / scale - 16.0).max(320.0);
                let avail_h = (wa.size.height as f64 / scale - 48.0).max(240.0);
                window_config.width = window_config.width.min(avail_w);
                window_config.height = window_config.height.min(avail_h);
                if let Some(mw) = window_config.min_width {
                    window_config.min_width = Some(mw.min(avail_w));
                }
                if let Some(mh) = window_config.min_height {
                    window_config.min_height = Some(mh.min(avail_h));
                }
            }

            let initial_phase = if show_intro {
                LoadPhase::Intro
            } else if server_reachable() {
                LoadPhase::AwaitingGame
            } else {
                LoadPhase::Offline
            };

            if initial_phase == LoadPhase::Intro {
                if let Some(url) = custom_url(INTRO_URL) {
                    window_config.url = url;
                }
            } else if initial_phase == LoadPhase::Offline {
                if let Some(url) = custom_url(OFFLINE_URL) {
                    window_config.url = url;
                }
            }

            let load_state = Arc::new(Mutex::new(LoadState {
                phase: initial_phase,
                since: Instant::now(),
                attempt: 1,
            }));
            let page_load_state = load_state.clone();

            let handle = app.handle().clone();
            let nav_handle = handle.clone();
            let mut builder = WebviewWindowBuilder::from_config(&handle, &window_config)?
                .on_navigation(|url| {
                    if is_game_url(url) || is_local_app_url(url) {
                        return true;
                    }
                    match url.scheme() {
                        "http" | "https" => {
                            open_in_default_browser(url);
                            false
                        }
                        _ => true,
                    }
                })
                .on_new_window(move |url, _features| {
                    if is_local_app_url(&url) {
                        return NewWindowResponse::Deny;
                    }
                    match url.scheme() {
                        "http" | "https" if is_game_url(&url) => {
                            if let Some(w) = nav_handle.get_webview_window("main") {
                                let _ = w.navigate(url);
                            }
                        }
                        "http" | "https" | "mailto" | "tel" => open_in_default_browser(&url),
                        _ => {}
                    }
                    NewWindowResponse::Deny
                })
                .on_page_load(move |window, payload| {
                    let url = payload.url();
                    let mut probe_attempt: Option<u64> = None;
                    {
                        let mut state = page_load_state.lock().unwrap_or_else(|e| e.into_inner());
                        match payload.event() {
                            PageLoadEvent::Started => {
                                if is_game_url(url) && state.phase != LoadPhase::AwaitingGame {
                                    state.phase = LoadPhase::AwaitingGame;
                                    state.since = Instant::now();
                                    state.attempt += 1;
                                }
                            }
                            PageLoadEvent::Finished => {
                                if is_game_url(url) {
                                    if state.phase == LoadPhase::AwaitingGame {
                                        probe_attempt = Some(state.attempt);
                                    }
                                } else if (url.scheme() == "offline"
                                    || url.host_str() == Some("offline.localhost"))
                                    && state.phase == LoadPhase::AwaitingGame
                                {
                                    state.phase = LoadPhase::Offline;
                                    state.since = Instant::now();
                                }
                            }
                        }
                    }
                    if let Some(attempt) = probe_attempt {
                        let probe_state = page_load_state.clone();
                        let probe_window = window.clone();
                        let verify_state = page_load_state.clone();
                        let verify_window = window.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_secs(4));
                            let go_offline = {
                                let mut state = verify_state.lock().unwrap_or_else(|e| e.into_inner());
                                if state.phase == LoadPhase::AwaitingGame
                                    && state.attempt == attempt
                                {
                                    state.phase = LoadPhase::Offline;
                                    state.since = Instant::now();
                                    true
                                } else {
                                    false
                                }
                            };
                            if go_offline {
                                navigate(&verify_window, OFFLINE_URL);
                            }
                        });
                        let _ = window.eval_with_callback(
                            "(function(){try{return 'OK42:' + document.title + ':' + (document.body ? document.body.innerText.slice(0,300) : '');}catch(e){return 'ERR42:' + e;}})()",
                            move |result: String| {
                                let go_offline = {
                                    let mut state = probe_state.lock().unwrap_or_else(|e| e.into_inner());
                                    if state.phase != LoadPhase::AwaitingGame
                                        || state.attempt != attempt
                                    {
                                        return;
                                    }
                                    let ok = result.contains("OK42:")
                                        && !result.contains("ERR_")
                                        && !result.contains("consigo chegar")
                                        && !result.contains("reach this page");
                                    if ok {
                                        state.phase = LoadPhase::Playing;
                                        state.since = Instant::now();
                                        false
                                    } else {
                                        state.phase = LoadPhase::Offline;
                                        state.since = Instant::now();
                                        true
                                    }
                                };
                                if go_offline {
                                    navigate(&probe_window, OFFLINE_URL);
                                }
                            },
                        );
                    }
                })
                .initialization_script(ANTI_FULLSCREEN_JS)
                .initialization_script(EXTERNAL_LINKS_JS);
            if !show_intro {
                builder = builder.initialization_script(WATERMARK_JS);
            }
            let window = builder.build()?;

            if first_run {
                create_shortcuts();
            }

            let monitor_state = load_state.clone();
            let monitor_window = window.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let (phase, elapsed) = {
                    let state = monitor_state.lock().unwrap_or_else(|e| e.into_inner());
                    (state.phase, state.since.elapsed())
                };
                match phase {
                    LoadPhase::AwaitingGame if elapsed >= GAME_LOAD_TIMEOUT => {
                        {
                            let mut state = monitor_state.lock().unwrap_or_else(|e| e.into_inner());
                            if state.phase == LoadPhase::AwaitingGame {
                                state.phase = LoadPhase::Offline;
                                state.since = Instant::now();
                            } else {
                                continue;
                            }
                        }
                        navigate(&monitor_window, OFFLINE_URL);
                    }
                    LoadPhase::Offline if elapsed >= OFFLINE_RETRY_DELAY => {
                        if server_reachable() {
                            {
                                let mut state = monitor_state.lock().unwrap_or_else(|e| e.into_inner());
                                if state.phase == LoadPhase::Offline {
                                    state.phase = LoadPhase::AwaitingGame;
                                    state.since = Instant::now();
                                    state.attempt += 1;
                                } else {
                                    continue;
                                }
                            }
                            navigate(&monitor_window, GAME_URL);
                        }
                    }
                    _ => {}
                }
            });

            if std::env::var_os("TAELE_SELFTEST_LINKS").is_some() {
                let w = window.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    let _ = w.eval("window.open('https://checkout.stripe.com/', '_blank')");
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    let _ = w.eval("location.href = 'https://example.com/'");
                });
            }

            if show_intro {
                let intro_state = load_state.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(INTRO_DURATION).await;
                    let target = if server_reachable() {
                        GAME_URL
                    } else {
                        OFFLINE_URL
                    };
                    {
                        let mut state = intro_state.lock().unwrap_or_else(|e| e.into_inner());
                        state.phase = if target == GAME_URL {
                            LoadPhase::AwaitingGame
                        } else {
                            LoadPhase::Offline
                        };
                        state.since = Instant::now();
                        state.attempt += 1;
                    }
                    navigate(&window, target);
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Falha ao iniciar o TaeleOnline");
}
