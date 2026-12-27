#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod access;
mod gecko;
#[cfg(target_os = "linux")]
mod privacy;
mod remote;
mod route;

use serde::Deserialize;
use std::borrow::Cow;
use std::error::Error;
use std::fs;
use std::path::{Component, Path, PathBuf};
use tauri::utils::assets::{AssetKey, AssetsIter, CspHash};
use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{Assets, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Project {
    schema: u32,
    gecko: bool,
    fullscreen: bool,
    zoom_enabled: bool,
    private_downloads: bool,
    anti_capture: bool,
    cache_enabled: bool,
    dom_storage: bool,
    autoplay: bool,
    third_party_cookies: bool,
    proxy: Option<tauri::Url>,
    routing: Option<route::Settings>,
    cleartext_hosts: Option<Vec<String>>,
    bootstrap: Option<String>,
    page: serde_json::Value,
    identifier: String,
    name: String,
    version: String,
    java_script: bool,
    zoom: u32,
    user_agent: Option<String>,
    entry: Option<String>,
    url: Option<String>,
    block_popups: bool,
    downloads: bool,
    fresh_session: bool,
    persist_cookies: bool,
    resume_last_page: bool,
    floating_back: bool,
    overscroll: bool,
    background: Option<[u8; 3]>,
    refresh_seconds: Option<u32>,
    show_countdown: bool,
    scripts: Vec<UserScript>,
}

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum RunAt {
    DocumentStart,
    DocumentEnd,
    DocumentIdle,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UserScript {
    run_at: RunAt,
    code: String,
}

fn initialization(target: &WebviewUrl, project: &Project) -> Result<Vec<String>, Box<dyn Error>> {
    let mut scripts = Vec::new();
    if !project.java_script {
        return Ok(scripts);
    }
    let scope = match target {
        WebviewUrl::External(url) => format!(
            "location.origin === {}",
            serde_json::to_string(&url.origin().ascii_serialization())?
        ),
        WebviewUrl::App(_) if cfg!(windows) => {
            "location.origin === 'http://tauri.localhost'".into()
        }
        WebviewUrl::App(_) => {
            "location.protocol === 'tauri:' && location.hostname === 'localhost'".into()
        }
        _ => return Err("Unexpected webview origin".into()),
    };
    #[cfg(target_os = "macos")]
    let scope = format!("!window.opener && ({scope})");
    let scoped =
        |body: &str| format!("(() => {{ if (window !== top || !({scope})) return;\n{body}\n}})();");
    if let Some(source) = &project.bootstrap {
        scripts.push(scoped(&format!("({source})({});", project.page)));
    }
    if project.resume_last_page {
        let WebviewUrl::External(entry) = target else {
            return Err("Reading history requires a website".into());
        };
        let entry = serde_json::to_string(entry.as_str())?;
        scripts.push(scoped(&format!(r#"
const entry = {entry};
const key = 'webtoapp:reading:' + new URL(entry).pathname;
const eligible = url => url.origin === location.origin && !url.username && !url.password &&
  !url.search && !url.hash && !url.pathname.startsWith('//');
const first = !sessionStorage.getItem(key);
sessionStorage.setItem(key, 'active');
let previous;
try {{
  previous = JSON.parse(localStorage.getItem(key));
}} catch (error) {{
  if (!(error instanceof SyntaxError)) throw error;
  localStorage.removeItem(key);
}}
if (previous && typeof previous.path === 'string' && previous.path.startsWith('/')) {{
  const saved = new URL(previous.path, location.origin);
  if (eligible(saved)) {{
    if (first && location.href === entry && saved.href !== entry) {{
      location.replace(saved.href);
      return;
    }}
    if (location.href === saved.href && Number.isFinite(previous.y) && previous.y > 0) {{
      window.addEventListener('load', () => window.scrollTo(0, previous.y), {{once:true}});
    }}
  }}
}}
const save = () => {{
  if (eligible(new URL(location.href))) localStorage.setItem(key, JSON.stringify({{path:location.pathname,y:window.scrollY}}));
}};
let pending;
window.addEventListener('scroll', () => {{
  clearTimeout(pending);
  pending = setTimeout(save, 150);
}}, {{passive:true}});
window.addEventListener('load', save, {{once:true}});
window.addEventListener('pagehide', save);"#)));
    }
    if !project.overscroll {
        scripts.push(scoped(
            r#"document.addEventListener('DOMContentLoaded', () => {
  document.documentElement.style.setProperty('overscroll-behavior', 'none', 'important');
}, {once:true});"#,
        ));
    }
    if project.floating_back {
        scripts.push(scoped(
            r#"const entries = [location.href];
let position = 0;
const nav = window.navigation;
const button = document.createElement('button');
button.type = 'button';
button.textContent = '←';
const language = navigator.language.split('-')[0];
button.setAttribute('aria-label', ({zh:'返回',ar:'رجوع',pt:'Voltar',es:'Atrás',fr:'Retour',de:'Zurück',ru:'Назад',ja:'戻る',ko:'뒤로'})[language] || 'Back');
button.style.cssText = 'all:initial;position:fixed;top:16px;left:16px;z-index:2147483647;cursor:pointer;background:rgba(0,0,0,.78);color:white;border-radius:50%;font:22px/40px system-ui;text-align:center;width:40px;height:40px;transition:opacity .25s';
let fade;
const show = () => {
  clearTimeout(fade);
  button.style.opacity = '1';
};
const dim = () => {
  clearTimeout(fade);
  fade = setTimeout(() => {
    if (!button.matches(':hover,:focus-visible')) button.style.opacity = '.35';
  }, 3000);
};
const previousDocument = history.length > 1 && typeof nav?.canGoBack !== 'boolean';
const canReturn = () => nav?.canGoBack || previousDocument || position > 0;
const update = () => {
  if (!canReturn()) {
    button.remove();
    clearTimeout(fade);
  } else if (!button.isConnected && document.documentElement) {
    document.documentElement.append(button);
    show();
    dim();
  }
};
button.addEventListener('click', event => {
  event.stopPropagation();
  if (canReturn()) history.back();
});
button.addEventListener('pointerenter', show);
button.addEventListener('pointerleave', dim);
button.addEventListener('focus', () => { show(); button.style.outline = '2px solid Highlight'; });
button.addEventListener('blur', () => { dim(); button.style.outline = 'none'; });
for (const method of ['pushState','replaceState']) {
  const original = history[method];
  history[method] = function(...args) {
    const result = Reflect.apply(original, this, args);
    if (method === 'pushState') {
      entries.splice(position + 1);
      if (entries.length >= history.length) entries.shift();
      position = entries.length;
    }
    entries[position] = location.href;
    update();
    return result;
  };
}
const traverse = () => {
  const url = location.href;
  if (position > 0 && entries[position - 1] === url) position--;
  else if (entries[position + 1] === url) position++;
  else if (entries.includes(url)) position = entries.lastIndexOf(url);
  else {
    entries.splice(position + 1);
    entries.push(url);
    position++;
  }
  update();
};
nav?.addEventListener('currententrychange', update);
document.addEventListener('DOMContentLoaded', update, {once:true});
window.addEventListener('pageshow', update);
window.addEventListener('popstate', traverse);
window.addEventListener('hashchange', () => {
  if (entries[position] !== location.href) traverse();
});"#,
        ));
    }
    for script in &project.scripts {
        let function = format!("function() {{\n{}\n}}", script.code);
        let body = match script.run_at {
            RunAt::DocumentStart => format!("({function}).call(window);"),
            RunAt::DocumentEnd => format!("document.addEventListener('DOMContentLoaded', {function}, {{once:true}});"),
            RunAt::DocumentIdle => format!("window.addEventListener('load', () => setTimeout({function}, 200), {{once:true}});"),
        };
        scripts.push(scoped(&body));
    }
    if let Some(seconds) = project.refresh_seconds {
        if !(5..=600).contains(&seconds) {
            return Err("Invalid refresh interval".into());
        }
        let countdown = project.show_countdown;
        scripts.push(scoped(&format!(r#"
window.addEventListener('load', () => {{
  const delay = {seconds} * 1000;
  if (!{countdown}) {{
    setTimeout(() => location.reload(), delay);
    return;
  }}
  const badge = document.createElement('button');
  badge.type = 'button';
  badge.style.cssText = 'all:initial;position:fixed;top:16px;right:16px;z-index:2147483647;cursor:pointer;background:rgba(0,0,0,.78);color:white;border-radius:18px;font:14px/36px system-ui;text-align:center;min-width:76px;padding:0 10px;box-shadow:0 1px 4px #0003';
  let remaining = delay;
  let deadline = performance.now() + remaining;
  let paused = false;
  let timer;
  const tick = () => {{
    clearTimeout(timer);
    if (!paused) remaining = Math.max(0, deadline - performance.now());
    if (!remaining) {{
      location.reload();
      return;
    }}
    const seconds = Math.ceil(remaining / 1000);
    badge.textContent = (paused ? '▶ ' : 'Ⅱ ') + seconds + 's';
    badge.setAttribute('aria-pressed', String(paused));
    if (!paused) timer = setTimeout(tick, remaining - (seconds - 1) * 1000);
  }};
  badge.addEventListener('click', event => {{
    event.stopPropagation();
    if (paused) deadline = performance.now() + remaining;
    else remaining = Math.max(0, deadline - performance.now());
    paused = !paused;
    tick();
  }});
  badge.addEventListener('focus', () => badge.style.outline = '2px solid Highlight');
  badge.addEventListener('blur', () => badge.style.outline = 'none');
  document.documentElement.append(badge);
  tick();
}}, {{once:true}});"#)));
    }
    Ok(scripts)
}

struct Site(PathBuf, Option<access::Key>);

impl Site {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        let bytes = fs::read(self.file(name)?).ok()?;
        match &self.1 {
            Some(key) => access::open(key, &format!("www/{name}"), &bytes),
            None => Some(bytes),
        }
    }
    fn file(&self, key: &str) -> Option<PathBuf> {
        let path = Path::new(key);
        if key.contains([':', '\\'])
            || !path.components().all(|p| matches!(p, Component::Normal(_)))
        {
            return None;
        }
        let file = self.0.join(path).canonicalize().ok()?;
        (file.starts_with(&self.0) && file.is_file()).then_some(file)
    }
}

impl<R: Runtime> Assets<R> for Site {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        self.read(key.as_ref().trim_start_matches('/'))
            .map(Cow::Owned)
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }

    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

fn save_target(destination: &mut PathBuf, directory: &Path) -> bool {
    let Some(name) = destination.file_name() else {
        return false;
    };
    let name = name.to_string_lossy();
    if name.starts_with('.')
        || name.contains(['/', '\\', ':'])
        || name.chars().any(char::is_control)
    {
        return false;
    }
    if !directory.is_absolute() || fs::create_dir_all(directory).is_err() {
        return false;
    }
    let (stem, extension) = name
        .rfind('.')
        .map_or((name.as_ref(), ""), |i| name.split_at(i));
    for n in 0..1000 {
        let path = if n == 0 {
            directory.join(name.as_ref())
        } else {
            directory.join(format!("{stem} ({n}){extension}"))
        };
        match path.symlink_metadata() {
            Ok(_) => continue,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                *destination = path;
                return true;
            }
            Err(_) => return false,
        }
    }
    false
}

fn permits(project: &Project, url: &tauri::Url) -> bool {
    match url.scheme() {
        "http" => {
            let Some(host) = url.host_str() else {
                return false;
            };
            (cfg!(windows) && project.entry.is_some() && host == "tauri.localhost")
                || project.cleartext_hosts.as_ref().is_none_or(|hosts| {
                    hosts
                        .iter()
                        .any(|h| h == host.trim_matches(['[', ']']).trim_end_matches('.'))
                })
        }
        "https" | "blob" | "about" => true,
        "tauri" => project.entry.is_some() && url.host_str() == Some("localhost"),
        _ => false,
    }
}

fn configure_window<'a, M: Manager<tauri::Wry>>(
    builder: WebviewWindowBuilder<'a, tauri::Wry, M>,
    app: tauri::AppHandle,
    project: std::sync::Arc<Project>,
) -> WebviewWindowBuilder<'a, tauri::Wry, M> {
    let mut builder = builder.incognito(project.fresh_session || !project.persist_cookies);
    let nav = project.clone();
    builder = builder
        .zoom_hotkeys_enabled(project.zoom_enabled)
        .content_protected(project.anti_capture)
        .on_navigation(move |url| permits(&nav, url));
    if let Some(proxy) = &project.proxy {
        builder = builder.proxy_url(proxy.clone());
    }
    if let Some(ua) = &project.user_agent {
        builder = builder.user_agent(ua);
    }
    if !project.java_script {
        builder = builder.disable_javascript();
    }
    if let Some([r, g, b]) = project.background {
        builder = builder.background_color(tauri::webview::Color(r, g, b, 255));
    }
    let downloads = project.downloads;
    let private = project.private_downloads;
    let policy = project.clone();
    builder
        .on_download(move |view, event| match event {
            DownloadEvent::Requested {
                url, destination, ..
            } => {
                if !downloads || (!permits(&policy, &url) && url.scheme() != "data") {
                    return false;
                }
                let directory = if private {
                    view.path()
                        .app_local_data_dir()
                        .map(|p| p.join("Downloads"))
                } else {
                    view.path()
                        .download_dir()
                        .or_else(|_| view.path().home_dir().map(|home| home.join("Downloads")))
                };
                directory.is_ok_and(|dir| save_target(destination, &dir))
            }
            _ => true,
        })
        .on_new_window(move |url, features| {
            if project.block_popups || !permits(&project, &url) {
                return NewWindowResponse::Deny;
            }
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let child = WebviewWindowBuilder::new(
                &app,
                format!("popup-{number}"),
                WebviewUrl::External("about:blank".parse().unwrap()),
            )
            .title(&project.name)
            .window_features(features);
            match configure_window(child, app.clone(), project.clone()).build() {
                Ok(window) => {
                    #[cfg(target_os = "linux")]
                    if project.anti_capture && privacy::protect(&window).is_err() {
                        let _ = window.close();
                        return NewWindowResponse::Deny;
                    }
                    NewWindowResponse::Create { window }
                }
                Err(error) => {
                    eprintln!("Cannot open window: {error}");
                    NewWindowResponse::Deny
                }
            }
        })
}

fn runtime_path() -> Result<PathBuf, Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let folder = exe.parent().ok_or("Missing executable directory")?;
    #[cfg(target_os = "macos")]
    let folder = folder.parent().ok_or("Missing Contents")?.join("Resources");
    Ok(folder.join("runtime"))
}

#[cfg(target_os = "linux")]
mod network_cache {
    use std::cell::RefCell;
    use std::time::{Duration, Instant};
    use webkit2gtk::{
        URIRequestExt, URIResponseExt, WebContext, WebResourceExt, WebView, WebViewExt,
    };

    thread_local! {
        static PENDING: RefCell<Option<(WebContext, Instant)>> = const { RefCell::new(None) };
    }

    pub fn watch(view: &WebView) {
        if view.is_ephemeral() {
            return;
        }
        view.connect_resource_load_started(|view, resource, request| {
            if request.http_method().as_deref() != Some("GET") {
                return;
            }
            let Some(context) = view.context() else {
                return;
            };
            resource.connect_finished(move |resource| {
                let Some(response) = resource.response() else {
                    return;
                };
                if response.status_code() != 200 {
                    return;
                }
                let Some(headers) = response.http_headers() else {
                    return;
                };
                let policy = headers.list("Cache-Control").unwrap_or_default();
                if policy
                    .split(',')
                    .any(|value| value.trim().eq_ignore_ascii_case("no-store"))
                {
                    return;
                }
                PENDING.with(|pending| {
                    pending.replace(Some((context.clone(), Instant::now())));
                });
            });
        });
    }

    pub fn handle(app: &tauri::AppHandle, event: tauri::RunEvent) {
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            if let Some((context, finished)) = PENDING.with(RefCell::take) {
                let remaining = Duration::from_millis(1250).saturating_sub(finished.elapsed());
                if !remaining.is_zero() {
                    api.prevent_exit();
                    let app = app.clone();
                    webkit2gtk::glib::timeout_add_local_once(remaining, move || {
                        drop(context);
                        app.exit(0);
                    });
                }
            }
        }
    }
}

struct MenuKey(Option<String>);

#[tauri::command]
fn page_action(
    window: tauri::WebviewWindow,
    key: tauri::State<'_, MenuKey>,
    token: String,
    action: String,
) -> Result<(), ()> {
    if window.label() != "main" || key.0.as_deref() != Some(token.as_str()) {
        return Err(());
    }
    match action.as_str() {
        "clear" => window.clear_all_browsing_data().map_err(|_| ()),
        "exit" => window.close().map_err(|_| ()),
        _ => Err(()),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = runtime_path()?;
    let Some((config, key)) = access::read(&root)? else {
        return Ok(());
    };
    let mut project: Project = serde_json::from_slice(&config)?;
    drop(config);
    if project.schema != 9
        || project.proxy.as_ref().is_some_and(|url| {
            !matches!(url.scheme(), "http" | "socks5")
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.port_or_known_default().is_none()
                || url.query().is_some()
                || url.fragment().is_some()
        })
        || (!project.java_script && (project.floating_back || !project.overscroll))
        || (project.resume_last_page
            && (!project.java_script || !project.persist_cookies || project.fresh_session))
        || !(2500..=50000).contains(&project.zoom)
        || project.name.trim().is_empty()
        || project.identifier.split('.').count() < 2
        || !project.identifier.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("Invalid desktop project identity or schema".into());
    }
    route::start(&mut project)?;
    let mut menu_key = None;
    if project.page["modules"]
        .as_array()
        .is_some_and(|modules| modules.iter().any(|m| m["id"] == "builtin-page-menu"))
    {
        use ring::rand::SecureRandom;
        let mut bytes = [0u8; 32];
        ring::rand::SystemRandom::new()
            .fill(&mut bytes)
            .map_err(|_| "Missing randomness")?;
        menu_key = Some(hex::encode(bytes));
        project.page["menuKey"] = serde_json::json!(menu_key);
    }
    #[cfg(target_os = "linux")]
    if project.anti_capture {
        gtk::glib::set_prgname(Some("io.webtoapp.protected"));
    }
    let mut context = tauri::generate_context!();
    context.package_info_mut().name = project.name.clone();
    context.package_info_mut().version = project.version.parse()?;
    context.config_mut().version = Some(project.version.clone());
    context.config_mut().identifier = project.identifier.clone();
    context.config_mut().product_name = Some(project.name.clone());
    let target = match (project.entry.clone(), project.url.clone()) {
        (Some(entry), None) => {
            let site = Site(root.join("www").canonicalize()?, key.clone());
            site.file(&entry).ok_or("Invalid website entry")?;
            context.set_assets(Box::new(site));
            WebviewUrl::App(entry.into())
        }
        (None, Some(address)) => {
            let url = tauri::Url::parse(&address)?;
            if !matches!(url.scheme(), "http" | "https")
                || url.host().is_none()
                || !permits(&project, &url)
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err("Unsupported website URL".into());
            }
            WebviewUrl::External(url)
        }
        _ => return Err("Expected a single website source".into()),
    };
    if project.gecko {
        if let Some(exe) = gecko::executable() {
            return gecko::launch(&exe, &root, &project, key);
        }
        let name = project.name;
        tauri::Builder::default().setup(move |app| {
            WebviewWindowBuilder::new(app, "missing", WebviewUrl::External("about:blank".parse()?))
                .title(name).inner_size(520., 200.)
                .initialization_script(r#"document.addEventListener('DOMContentLoaded', () => {
                  document.body.style.cssText = 'font:17px/1.6 system-ui;padding:26px;color-scheme:light dark';
                  document.body.textContent = (navigator.language.startsWith('zh') ?
                    '此应用使用 Gecko。请安装桌面版 Firefox 后重新启动应用。' :
                    'This app uses Gecko. Install Firefox for desktop and reopen the app.') + '  https://www.mozilla.org/firefox/';
                });"#).build()?;
            Ok(())
        }).run(context)?;
        return Ok(());
    }
    let scripts = initialization(&target, &project)?;
    let icon = tauri::image::Image::from_path(root.join("icon.png"))?;
    let builder = tauri::Builder::default()
        .manage(MenuKey(menu_key))
        .invoke_handler(tauri::generate_handler![page_action])
        .setup(move |app| {
            if app.state::<MenuKey>().0.is_some() {
                let capability = tauri::ipc::CapabilityBuilder::new("desktop-page-menu")
                    .window("main")
                    .permission("allow-page-action");
                let capability = if let WebviewUrl::External(url) = &target {
                    capability
                        .local(false)
                        .remote(format!("{}/*", url.origin().ascii_serialization()))
                } else {
                    capability
                };
                app.add_capability(capability)?;
            }
            let name = project.name.clone();
            if project
                .user_agent
                .as_ref()
                .is_some_and(|ua| ua.chars().any(char::is_control))
            {
                return Err("Invalid user agent".into());
            }
            let project = std::sync::Arc::new(project);
            let mut builder = configure_window(
                WebviewWindowBuilder::new(app, "main", target),
                app.handle().clone(),
                project.clone(),
            );
            for script in scripts {
                builder = builder.initialization_script(script);
            }
            let window = builder
                .title(name.clone())
                .inner_size(1060.0, 720.0)
                .fullscreen(project.fullscreen)
                .icon(icon)?
                .on_document_title_changed(move |window, title| {
                    if !title.is_empty() {
                        if let Err(error) = window.set_title(&format!("{name} — {title}")) {
                            eprintln!("Window title: {error}");
                        }
                    }
                })
                .build()?;
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            {
                #[cfg(target_os = "linux")]
                if project.anti_capture {
                    privacy::protect(&window)?;
                }
                #[cfg(target_os = "linux")]
                let autoplay = project.autoplay;
                #[cfg(target_os = "linux")]
                let storage = project.dom_storage;
                let allowed = !project.block_popups && project.java_script;
                #[cfg(target_os = "linux")]
                let persistent =
                    project.persist_cookies && !project.fresh_session && project.url.is_some();
                window.with_webview(move |platform| {
                    #[cfg(target_os = "macos")]
                    unsafe {
                        let view = &*platform.inner().cast::<objc2_web_kit::WKWebView>();
                        view.configuration()
                            .preferences()
                            .setJavaScriptCanOpenWindowsAutomatically(allowed);
                    }
                    #[cfg(target_os = "linux")]
                    {
                        use webkit2gtk::{SettingsExt, WebViewExt};
                        if persistent {
                            network_cache::watch(&platform.inner());
                        }
                        if let Some(settings) = platform.inner().settings() {
                            settings.set_javascript_can_open_windows_automatically(allowed);
                            settings.set_media_playback_requires_user_gesture(!autoplay);
                            settings.set_enable_html5_local_storage(storage);
                        }
                    }
                })?;
            }
            if project.zoom != 10000 {
                window.set_zoom(f64::from(project.zoom) / 10000.0)?;
            }
            Ok(())
        });
    #[cfg(target_os = "linux")]
    builder.build(context)?.run(network_cache::handle);
    #[cfg(not(target_os = "linux"))]
    builder.run(context)?;
    Ok(())
}
