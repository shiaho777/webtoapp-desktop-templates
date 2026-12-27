use super::{initialization, Project, Site};
use serde_json::{json, Value};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{Url, WebviewUrl};
use tiny_http::{Header, Method, Response, Server};

pub fn executable() -> Option<PathBuf> {
    let mut paths = Vec::new();
    if let Some(path) = std::env::var_os("WTA_FIREFOX_BIN") {
        paths.push(PathBuf::from(path));
    }
    #[cfg(target_os = "macos")]
    {
        let binary = "Applications/Firefox.app/Contents/MacOS/firefox";
        paths.push(Path::new("/").join(binary));
        if let Some(home) = dirs::home_dir() {
            paths.push(home.join(binary));
        }
    }
    #[cfg(target_os = "windows")]
    for key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(root) = std::env::var_os(key) {
            paths.push(PathBuf::from(root).join("Mozilla Firefox/firefox.exe"));
        }
    }
    #[cfg(target_os = "linux")]
    for path in [
        "/usr/bin/firefox",
        "/usr/bin/firefox-esr",
        "/opt/firefox/firefox",
    ] {
        paths.push(PathBuf::from(path));
    }
    paths.into_iter().find(|p| p.is_absolute() && p.is_file())
}

fn local_site(
    root: &Path,
    entry: &str,
    key: Option<super::access::Key>,
) -> Result<Url, Box<dyn Error>> {
    let site = Site(root.join("www").canonicalize()?, key);
    site.file(entry).ok_or("Missing web entry")?;
    let server = Server::http("127.0.0.1:0").map_err(std::io::Error::other)?;
    let host = server.server_addr().to_string();
    let mut url = Url::parse(&format!("http://{host}/"))?;
    url.set_path(entry);
    let origin = url.origin().ascii_serialization();
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let allowed = matches!(request.method(), Method::Get | Method::Head)
                && request
                    .headers()
                    .iter()
                    .any(|h| h.field.equiv("Host") && h.value.as_str() == host)
                && request.headers().iter().all(|h| {
                    (!h.field.equiv("Origin") || h.value.as_str() == origin)
                        && (!h.field.equiv("Sec-Fetch-Site")
                            || matches!(h.value.as_str(), "same-origin" | "none"))
                });
            let path = request.url().split('?').next().unwrap_or_default();
            let name = percent_encoding::percent_decode_str(path.trim_start_matches('/'))
                .decode_utf8()
                .ok();
            let Some((name, bytes)) = name
                .filter(|_| allowed)
                .and_then(|n| site.read(&n).map(|bytes| (n, bytes)))
            else {
                let _ = request.respond(Response::empty(404));
                continue;
            };
            let mime = mime_guess::from_path(name.as_ref()).first_or_octet_stream();
            let response = Response::from_data(bytes)
                .with_header(Header::from_bytes("Content-Type", mime.as_ref()).unwrap())
                .with_header(
                    Header::from_bytes("Cross-Origin-Resource-Policy", "same-origin").unwrap(),
                )
                .with_header(Header::from_bytes("X-Content-Type-Options", "nosniff").unwrap());
            let _ = request.respond(response);
        }
    });
    Ok(url)
}

pub fn launch(
    exe: &Path,
    root: &Path,
    project: &Project,
    key: Option<super::access::Key>,
) -> Result<(), Box<dyn Error>> {
    let data = dirs::data_local_dir()
        .ok_or("Missing data folder")?
        .join(&project.identifier);
    let ephemeral = project.fresh_session || !project.persist_cookies;
    let temp = ephemeral
        .then(|| tempfile::Builder::new().prefix("wta-").tempdir())
        .transpose()?;
    let profile = temp
        .as_ref()
        .map(|t| t.path().to_owned())
        .unwrap_or_else(|| data.join("gecko"));
    fs::create_dir_all(&profile)?;
    let target = match (&project.entry, &project.url) {
        (Some(entry), None) => local_site(root, entry, key)?,
        (None, Some(address)) => Url::parse(address)?,
        _ => return Err("Invalid Gecko entry".into()),
    };
    let scripts = initialization(&WebviewUrl::External(target.clone()), project)?;
    let options = json!({
        "url": target.as_str(), "name": project.name, "scripts": scripts,
        "zoom": project.zoom, "fullscreen": project.fullscreen,
        "zoomEnabled": project.zoom_enabled, "blockPopups": project.block_popups,
        "downloads": project.downloads, "cleartextHosts": project.cleartext_hosts,
        "protect":project.anti_capture, "privateDownloads":project.private_downloads,
        "menuKey": project.page["menuKey"],
        "local": project.entry.is_some(), "background": project.background
    });
    let mut prefs = json!({
        "toolkit.defaultChromeURI": "chrome://webtoapp/content/main.xhtml",
        "browser.chromeURL": "chrome://webtoapp/content/main.xhtml",
        "browser.cache.disk.enable": project.cache_enabled && !ephemeral,
        "browser.cache.memory.enable": project.cache_enabled,
        "browser.cache.check_doc_frequency": if project.cache_enabled {3} else {1},
        "dom.disable_open_during_load": project.block_popups,
        "dom.storage.enabled": project.dom_storage,
        "javascript.enabled": project.java_script,
        "browser.download.useDownloadDir": true,
        "browser.download.folderList": if project.private_downloads {2} else {1},
        "browser.download.dir": data.join("Downloads"),
        "browser.shell.checkDefaultBrowser": false,
        "media.autoplay.default": if project.autoplay {0} else {1},
        "network.proxy.type": 5,
        "network.proxy.no_proxies_on": "localhost, 127.0.0.1, ::1",
        "browser.sessionstore.resume_from_crash": false,
        "browser.formfill.enable": !ephemeral,
        "browser.cache.offline.enable": project.cache_enabled && !ephemeral,
        "network.dns.disablePrefetch": project.proxy.is_some(),
        "network.prefetch-next": project.proxy.is_none(),
        "network.http.speculative-parallel-limit": if project.proxy.is_some() {0} else {6},
        "network.cookie.cookieBehavior": if project.third_party_cookies {0} else {1},
        "dom.security.https_only_mode": false,
        "general.useragent.override": project.user_agent
    });
    if let Some(proxy) = &project.proxy {
        let host = proxy.host_str().ok_or("Missing proxy host")?;
        let port = proxy.port_or_known_default().ok_or("Missing proxy port")?;
        prefs["network.proxy.type"] = json!(1);
        let protocols: &[&str] = if proxy.scheme() == "socks5" {
            &["socks"]
        } else {
            &["http", "ssl"]
        };
        for protocol in protocols {
            prefs[format!("network.proxy.{protocol}")] = json!(host);
            prefs[format!("network.proxy.{protocol}_port")] = json!(port);
        }
    }
    let mut source = String::new();
    for (key, value) in prefs.as_object().unwrap() {
        if *value != Value::Null {
            source.push_str(&format!("user_pref(\"{key}\", {value});\n"));
        }
    }
    fs::write(profile.join("user.js"), source)?;
    let launch_dir = tempfile::Builder::new().prefix("wta-launch-").tempdir()?;
    let config = launch_dir.path().join("webtoapp.json");
    fs::write(&config, serde_json::to_vec(&options)?)?;
    let mut command = Command::new(exe);
    command
        .env("WEBTOAPP_LAUNCH", &config)
        .arg("-app")
        .arg(root.join("gecko/application.ini"))
        .arg("-no-remote")
        .arg("-profile")
        .arg(&profile);
    #[cfg(target_os = "linux")]
    if project.anti_capture {
        command
            .env("MOZ_APP_REMOTINGNAME", "io.webtoapp.protected")
            .arg("--name")
            .arg("io.webtoapp.protected");
    }
    #[cfg(target_os = "windows")]
    command.arg("-wait-for-browser");
    let status = command.status();
    launch_dir.close()?;
    if !status?.success() {
        return Err("Firefox failed to run the project".into());
    }
    Ok(())
}
