use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use serde::{Deserialize, Serialize};
use tauri::command;
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppInfo {
    pub path: String,
    pub app_type: String,
    pub size_mb: f64,
    pub app_name: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TypeStat {
    pub app_type: String,
    pub count: usize,
    pub total_size_mb: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ScanResult {
    pub stats: Vec<TypeStat>,
    pub apps: Vec<AppInfo>,
    pub total_framework_size_mb: f64,
    pub total_apps: usize,
    pub total_size_mb: f64,
}

fn get_app_size(app_path: &Path) -> f64 {
    if let Ok(output) = Command::new("du").arg("-sk").arg(app_path).output() {
        if let Ok(size_str) = String::from_utf8(output.stdout) {
            if let Some(size_kb) = size_str.split_whitespace().next() {
                if let Ok(size_kb) = size_kb.parse::<f64>() {
                    return size_kb / 1024.0; // 转换为 MB
                }
            }
        }
    }
    0.0
}

fn get_framework_size(app_path: &Path, app_type: &str) -> f64 {
    let frameworks_path = app_path.join("Contents/Frameworks");
    let resources_path = app_path.join("Contents/Resources");
    let mut total = 0.0;

    match app_type {
        "Electron" | "Mini Electron" => {
            let fw = frameworks_path.join("Electron Framework.framework");
            if fw.exists() {
                if let Ok(output) = Command::new("du").arg("-sk").arg(&fw).output() {
                    if let Ok(size_str) = String::from_utf8(output.stdout) {
                        if let Some(size_kb) = size_str.split_whitespace().next() {
                            if let Ok(size_kb) = size_kb.parse::<f64>() {
                                total += size_kb / 1024.0;
                            }
                        }
                    }
                }
            }
        }
        "CEF" => {
            let fw = frameworks_path.join("libcef.framework");
            if fw.exists() {
                if let Ok(output) = Command::new("du").arg("-sk").arg(&fw).output() {
                    if let Ok(size_str) = String::from_utf8(output.stdout) {
                        if let Some(size_kb) = size_str.split_whitespace().next() {
                            if let Ok(size_kb) = size_kb.parse::<f64>() {
                                total += size_kb / 1024.0;
                            }
                        }
                    }
                }
            }
        }
        "CefSharp" => {
            let fw = frameworks_path.join("CefSharp.framework");
            if fw.exists() {
                if let Ok(output) = Command::new("du").arg("-sk").arg(&fw).output() {
                    if let Ok(size_str) = String::from_utf8(output.stdout) {
                        if let Some(size_kb) = size_str.split_whitespace().next() {
                            if let Ok(size_kb) = size_kb.parse::<f64>() {
                                total += size_kb / 1024.0;
                            }
                        }
                    }
                }
            }
        }
        "NWJS" => {
            let nw = resources_path.join("nwjs.app");
            if nw.exists() {
                if let Ok(output) = Command::new("du").arg("-sk").arg(&nw).output() {
                    if let Ok(size_str) = String::from_utf8(output.stdout) {
                        if let Some(size_kb) = size_str.split_whitespace().next() {
                            if let Ok(size_kb) = size_kb.parse::<f64>() {
                                total += size_kb / 1024.0;
                            }
                        }
                    }
                }
            }
            let pkg = resources_path.join("package.nw");
            if pkg.exists() {
                if let Ok(output) = Command::new("du").arg("-sk").arg(&pkg).output() {
                    if let Ok(size_str) = String::from_utf8(output.stdout) {
                        if let Some(size_kb) = size_str.split_whitespace().next() {
                            if let Ok(size_kb) = size_kb.parse::<f64>() {
                                total += size_kb / 1024.0;
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }

    total
}

fn detect_app_type(app_path: &Path) -> Option<String> {
    let frameworks = app_path.join("Contents/Frameworks");
    let resources = app_path.join("Contents/Resources");
    let plist_path = app_path.join("Contents/Info.plist");

    // 方法 1: 检查 Electron Framework
    if frameworks.join("Electron Framework.framework").exists() {
        return Some("Electron".to_string());
    }

    // 方法 2: 检查资源文件内容
    let keywords = [
        ("Mini Electron", "MINI_ELECTRON"),
        ("Mini Blink", "MINI_BLINK"),
        ("Electron", "ELECTRON"),
        ("NWJS", "NWJS"),
        ("CefSharp", "CEF_SHARP"),
        ("CEF", "LIBCEF"),
    ];

    for fname in &["app.asar", "package.nw", "nwjs.app", "cef.pak", "libcef.dll"] {
        let fpath = resources.join(fname);
        if fpath.exists() {
            if let Ok(data) = fs::read(&fpath) {
                let slice = &data[..data.len().min(4096)];
                let content = String::from_utf8_lossy(slice);
                for (type_name, keyword) in &keywords {
                    if content.contains(keyword) {
                        return Some(type_name.to_string());
                    }
                }
            }
        }
    }

    // 方法 3: 检查 Info.plist
    if plist_path.exists() {
        if let Ok(data) = fs::read(&plist_path) {
            let cursor = std::io::Cursor::new(data);
            if let Ok(plist) = plist::Value::from_reader_xml(cursor) {
                if let Some(dict) = plist.as_dictionary() {
                    if let Some(exec_name) = dict.get("CFBundleExecutable") {
                        if let Some(exec_str) = exec_name.as_string() {
                            let exec_lower = exec_str.to_lowercase();
                            if exec_lower.contains("electron") {
                                return Some("Electron".to_string());
                            }
                            if exec_lower.contains("nwjs") {
                                return Some("NWJS".to_string());
                            }
                            if exec_lower.contains("cef") {
                                return Some("CEF".to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 方法 4: 检查 Frameworks 目录
    if frameworks.join("libcef.framework").exists() {
        return Some("CEF".to_string());
    }
    if frameworks.join("CefSharp.framework").exists() {
        return Some("CefSharp".to_string());
    }

    None
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[command]
fn scan_for_apps() -> Result<ScanResult, String> {
    println!("Starting app scan...");
    
    let search_paths = vec![
        PathBuf::from("/Applications"),
        dirs::home_dir().unwrap_or_default().join("Applications"),
    ];

    let mut apps = Vec::new();

    for search_path in search_paths {
        if !search_path.exists() {
            println!("Path does not exist: {}", search_path.display());
            continue;
        }

        println!("Scanning path: {}", search_path.display());

        let walker = WalkDir::new(&search_path)
            .min_depth(1)
            .max_depth(3)
            .into_iter()
            .filter_entry(|e| {
                // 如果是 .app 目录，不要进入其内部
                if e.path().extension().map_or(false, |ext| ext == "app") {
                    return true;
                }
                // 否则继续遍历
                !e.path().to_string_lossy().contains(".app/")
            });

        for entry in walker {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    if path.extension().map_or(false, |ext| ext == "app") {
                        println!("Checking app: {}", path.display());
                        if let Some(app_type) = detect_app_type(path) {
                            let size_mb = get_app_size(path);
                            let app_name = path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .replace(".app", "");

                            println!("Detected {} app: {} ({:.1} MB)", app_type, app_name, size_mb);

                            apps.push(AppInfo {
                                path: path.display().to_string(),
                                app_type,
                                size_mb,
                                app_name,
                            });
                        }
                    }
                }
                Err(err) => {
                    println!("Scan error: {}", err);
                    continue;
                }
            }
        }
    }

    println!("Scan completed, detected {} apps", apps.len());

    // 统计每种类型的数量和体积
    let mut type_stats: HashMap<String, (usize, f64)> = HashMap::new();
    for app in &apps {
        let stat = type_stats.entry(app.app_type.clone()).or_insert((0, 0.0));
        stat.0 += 1;
        stat.1 += app.size_mb;
    }

    let stats: Vec<TypeStat> = type_stats
        .into_iter()
        .map(|(app_type, (count, total_size_mb))| TypeStat {
            app_type,
            count,
            total_size_mb,
        })
        .collect();

    // 计算框架文件总体积
    let total_framework_size_mb: f64 = apps
        .iter()
        .map(|app| get_framework_size(Path::new(&app.path), &app.app_type))
        .sum();

    let total_apps = apps.len();
    let total_size_mb: f64 = apps.iter().map(|app| app.size_mb).sum();

    println!("Statistics completed:");
    for stat in &stats {
        println!("  {}: {} apps, total size {:.1} MB", stat.app_type, stat.count, stat.total_size_mb);
    }
    println!("Total framework size: {:.1} MB", total_framework_size_mb);

    Ok(ScanResult {
        stats,
        apps,
        total_framework_size_mb,
        total_apps,
        total_size_mb,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, scan_for_apps])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
