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
    if project.schema != 2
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
    context.config_mut().version = Some(project.version);
    context.config_mut().identifier = project.identifier;
    context.config_mut().product_name = Some(project.name.clone());
    let target = match (project.entry, project.url) {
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
