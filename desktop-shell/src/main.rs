#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use serde::Deserialize;
use std::borrow::Cow;
use std::error::Error;
use std::fs;
use std::path::{Component, Path, PathBuf};
use tauri::utils::assets::{AssetKey, AssetsIter, CspHash};
use tauri::{Assets, Runtime, WebviewUrl, WebviewWindowBuilder};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Project {
    schema: u32,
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
    let scoped =
        |body: &str| format!("(() => {{ if (window !== top || !({scope})) return;\n{body}\n}})();");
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
  const end = Date.now() + delay;
  setTimeout(() => location.reload(), delay);
  if (!{countdown}) return;
  const badge = document.createElement('span');
  badge.setAttribute('aria-hidden', 'true');
  badge.style.cssText = 'position:fixed;right:16px;bottom:16px;z-index:2147483647;pointer-events:none;background:rgba(0,0,0,.7);color:white;border-radius:14px;font:13px/24px system-ui;padding:0 10px';
  const tick = () => {{ badge.textContent = '↻ ' + Math.max(0,Math.ceil((end-Date.now())/1000)) + 's'; }};
  tick();
  document.documentElement.append(badge);
  setInterval(tick, 1000);
}}, {{once:true}});"#)));
    }
    Ok(scripts)
}

struct Site(PathBuf);

impl Site {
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
        let path = self.file(key.as_ref().trim_start_matches('/'))?;
        Some(Cow::Owned(fs::read(path).ok()?))
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }

    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

fn runtime_path() -> Result<PathBuf, Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let folder = exe.parent().ok_or("Missing executable directory")?;
    #[cfg(target_os = "macos")]
    let folder = folder.parent().ok_or("Missing Contents")?.join("Resources");
    Ok(folder.join("runtime"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = runtime_path()?;
    let project: Project = serde_json::from_slice(&fs::read(root.join("config.json"))?)?;
    if project.schema != 3
        || !(2500..=50000).contains(&project.zoom)
        || project.name.trim().is_empty()
        || project.identifier.split('.').count() < 2
        || !project.identifier.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("Invalid desktop project identity or schema".into());
    }
    let mut context = tauri::generate_context!();
    context.package_info_mut().name = project.name.clone();
    context.package_info_mut().version = project.version.parse()?;
    context.config_mut().version = Some(project.version.clone());
    context.config_mut().identifier = project.identifier.clone();
    context.config_mut().product_name = Some(project.name.clone());
    let target = match (project.entry.clone(), project.url.clone()) {
        (Some(entry), None) => {
            let site = Site(root.join("www").canonicalize()?);
            site.file(&entry).ok_or("Invalid website entry")?;
            context.set_assets(Box::new(site));
            WebviewUrl::App(entry.into())
        }
        (None, Some(address)) => {
            let url = tauri::Url::parse(&address)?;
            if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
                return Err("Unsupported website URL".into());
            }
            WebviewUrl::External(url)
        }
        _ => return Err("Expected a single website source".into()),
    };
    let scripts = initialization(&target, &project)?;
    let icon = tauri::image::Image::from_path(root.join("icon.png"))?;
    tauri::Builder::default()
        .setup(move |app| {
            let name = project.name;
            let mut builder = WebviewWindowBuilder::new(app, "main", target);
            if let Some(ua) = project.user_agent {
                if ua.chars().any(char::is_control) {
                    return Err("Invalid user agent".into());
                }
                builder = builder.user_agent(&ua);
            }
            if !project.java_script {
                builder = builder.disable_javascript();
            }
            if let Some([r, g, b]) = project.background {
                builder = builder.background_color(tauri::webview::Color(r, g, b, 255));
            }
            if !project.downloads {
                builder = builder.on_download(|_, _| false);
            }
            if project.block_popups {
                builder = builder.on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);
            }
            for script in scripts {
                builder = builder.initialization_script(script);
            }
            let window = builder
                .title(name.clone())
                .inner_size(1060.0, 720.0)
                .icon(icon)?
                .on_document_title_changed(move |window, title| {
                    if !title.is_empty() {
                        if let Err(error) = window.set_title(&format!("{name} — {title}")) {
                            eprintln!("Window title: {error}");
                        }
                    }
                })
                .build()?;
            if project.zoom != 10000 {
                window.set_zoom(f64::from(project.zoom) / 10000.0)?;
            }
            Ok(())
        })
        .run(context)?;
    Ok(())
}
