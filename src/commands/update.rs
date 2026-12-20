//! Self-update command (`gp update` / `greenprofiler update`).
//! Checks GitHub Releases for `greenprofiler/greenprofiler`, compares semantic versions,
//! notifies if already on the latest version, or downloads & replaces local binaries.

use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO_SLUG: &str = "greenprofiler/greenprofiler";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn execute(check_only: bool) {
    println!(
        "[GreenProfiler] Memeriksa pembaruan (versi terpasang: v{})...",
        CURRENT_VERSION
    );

    let release = match fetch_latest_release() {
        Ok(val) => val,
        Err(err) => {
            eprintln!("[GreenProfiler] Gagal memeriksa pembaruan: {}", err);
            eprintln!(
                "            Pastikan koneksi internet aktif atau cek manual di https://github.com/{}/releases",
                REPO_SLUG
            );
            return;
        }
    };

    let tag_name = release
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    if tag_name.is_empty() {
        eprintln!("[GreenProfiler] Respons rilis GitHub tidak memiliki tag versi yang valid.");
        return;
    }

    let latest_ver = tag_name.trim_start_matches('v');
    let current_tuple = parse_semver(CURRENT_VERSION);
    let latest_tuple = parse_semver(latest_ver);

    if latest_tuple <= current_tuple {
        println!(
            "[GreenProfiler] Sudah menggunakan versi terbaru (v{} - latest version).",
            CURRENT_VERSION
        );
        return;
    }

    println!(
        "[GreenProfiler] Versi baru tersedia: v{} -> v{}",
        CURRENT_VERSION, latest_ver
    );

    if check_only {
        println!(
            "            Jalankan 'gp update' atau 'greenprofiler update' untuk memperbarui."
        );
        return;
    }

    let suffix = match platform_asset_suffix() {
        Some(s) => s,
        None => {
            eprintln!(
                "[GreenProfiler] Platform {}/{} belum didukung auto-update biner.",
                env::consts::OS,
                env::consts::ARCH
            );
            eprintln!(
                "            Perbarui manual dengan: cargo install --git https://github.com/{}.git --force",
                REPO_SLUG
            );
            return;
        }
    };

    let Some((asset_name, download_url)) = find_matching_asset(&release, suffix) else {
        eprintln!(
            "[GreenProfiler] Paket rilis untuk platform '{}' belum tersedia pada rilis {}.",
            suffix, tag_name
        );
        eprintln!(
            "            Unduh manual di: https://github.com/{}/releases/tag/{}",
            REPO_SLUG, tag_name
        );
        return;
    };

    println!("[GreenProfiler] Mengunduh {}...", asset_name);

    if let Err(err) = download_and_install(&asset_name, &download_url, latest_ver) {
        eprintln!("[GreenProfiler] Gagal memasang pembaruan: {}", err);
        eprintln!(
            "            Anda dapat mengunduh manual dari: {}",
            download_url
        );
    }
}

fn parse_semver(version: &str) -> (u32, u32, u32) {
    let clean = version
        .trim()
        .trim_start_matches('v')
        .split('-')
        .next()
        .unwrap_or("");
    let mut parts = clean.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    (major, minor, patch)
}

fn platform_asset_suffix() -> Option<&'static str> {
    match (env::consts::OS, env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x64.zip"),
        ("linux", "x86_64") => Some("linux-x64.zip"),
        ("macos", "x86_64") => Some("darwin-x64.zip"),
        ("macos", "aarch64") => Some("darwin-arm64.zip"),
        _ => None,
    }
}

fn find_matching_asset(release: &Value, suffix: &str) -> Option<(String, String)> {
    let assets = release.get("assets")?.as_array()?;
    for asset in assets {
        let name = asset.get("name").and_then(Value::as_str)?;
        let url = asset.get("browser_download_url").and_then(Value::as_str)?;
        if name.ends_with(suffix) {
            return Some((name.to_string(), url.to_string()));
        }
    }
    None
}

fn fetch_latest_release() -> Result<Value, String> {
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", REPO_SLUG);

    // Primary: curl (available by default on Windows 10/11, macOS, and Linux)
    let curl_out = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "20",
            "-H",
            "User-Agent: GreenProfiler-Updater",
            "-H",
            "Accept: application/vnd.github+json",
            &api_url,
        ])
        .output();

    if let Ok(output) = curl_out {
        if output.status.success() {
            let body = String::from_utf8_lossy(&output.stdout);
            return serde_json::from_str(&body)
                .map_err(|e| format!("Gagal mem-parsing JSON rilis GitHub: {}", e));
        }
    }

    // Fallback on Windows: PowerShell Invoke-RestMethod
    #[cfg(target_os = "windows")]
    {
        let ps_cmd = format!(
            "$r = Invoke-RestMethod -Uri '{}' -Headers @{{'User-Agent'='GreenProfiler-Updater';'Accept'='application/vnd.github+json'}}; $r | ConvertTo-Json -Depth 6",
            api_url
        );
        let ps_out = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .output()
            .map_err(|e| format!("Tidak dapat menjalankan curl maupun PowerShell: {}", e))?;

        if ps_out.status.success() {
            let body = String::from_utf8_lossy(&ps_out.stdout);
            return serde_json::from_str(&body)
                .map_err(|e| format!("Gagal mem-parsing JSON rilis GitHub: {}", e));
        }

        let stderr = String::from_utf8_lossy(&ps_out.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Tidak dapat terhubung ke GitHub Releases API.".to_string()
        } else {
            stderr
        });
    }

    #[cfg(not(target_os = "windows"))]
    Err("Gagal menghubungi GitHub Releases API melalui curl.".to_string())
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let dest_str = dest.to_string_lossy().to_string();
    let curl_status = Command::new("curl")
        .args([
            "-fL",
            "--connect-timeout",
            "15",
            "--max-time",
            "120",
            "-H",
            "User-Agent: GreenProfiler-Updater",
            "-o",
            &dest_str,
            url,
        ])
        .status();

    if let Ok(status) = curl_status {
        if status.success() && dest.exists() {
            return Ok(());
        }
    }

    #[cfg(target_os = "windows")]
    {
        let ps_cmd = format!(
            "Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing",
            url,
            dest_str.replace('\'', "''")
        );
        let ps_status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .status()
            .map_err(|e| format!("Gagal mengunduh file pembaruan: {}", e))?;

        if ps_status.success() && dest.exists() {
            return Ok(());
        }
    }

    Err("Unduhan gagal diselesaikan.".to_string())
}

fn extract_zip(zip_path: &Path, extract_dir: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let ps_cmd = format!(
            "Expand-Archive -Force -Path '{}' -DestinationPath '{}'",
            zip_path.to_string_lossy().replace('\'', "''"),
            extract_dir.to_string_lossy().replace('\'', "''")
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .status()
            .map_err(|e| format!("Gagal mengekstrak arsip zip: {}", e))?;
        if !status.success() {
            return Err("Expand-Archive gagal mengekstrak paket rilis.".to_string());
        }
        return Ok(());
    }

    #[cfg(not(target_os = "windows"))]
    {
        let status = Command::new("unzip")
            .args([
                "-o",
                "-q",
                &zip_path.to_string_lossy(),
                "-d",
                &extract_dir.to_string_lossy(),
            ])
            .status()
            .map_err(|e| format!("Gagal menjalankan unzip: {}", e))?;
        if !status.success() {
            return Err("unzip gagal mengekstrak paket rilis.".to_string());
        }
        Ok(())
    }
}

fn download_and_install(asset_name: &str, url: &str, latest_ver: &str) -> Result<(), String> {
    let current_exe = env::current_exe()
        .map_err(|e| format!("Tidak dapat menentukan lokasi executable saat ini: {}", e))?;
    let install_dir = current_exe
        .parent()
        .ok_or_else(|| "Direktori instalasi tidak valid.".to_string())?;

    let temp_root: PathBuf = env::temp_dir().join(format!("greenprofiler-update-{}", latest_ver));
    if temp_root.exists() {
        let _ = fs::remove_dir_all(&temp_root);
    }
    fs::create_dir_all(&temp_root)
        .map_err(|e| format!("Gagal membuat folder sementara: {}", e))?;

    let zip_path = temp_root.join(asset_name);
    let extract_dir = temp_root.join("extracted");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Gagal membuat folder ekstraksi: {}", e))?;

    download_file(url, &zip_path)?;
    extract_zip(&zip_path, &extract_dir)?;

    #[cfg(target_os = "windows")]
    let bin_names = ["greenprofiler.exe", "gp.exe"];
    #[cfg(not(target_os = "windows"))]
    let bin_names = ["greenprofiler", "gp"];

    let mut installed_count = 0usize;
    for bin_name in bin_names {
        let src_bin = extract_dir.join(bin_name);
        if !src_bin.exists() {
            continue;
        }
        let dst_bin = install_dir.join(bin_name);
        replace_binary(&src_bin, &dst_bin)?;
        installed_count += 1;
    }

    let _ = fs::remove_dir_all(&temp_root);

    if installed_count == 0 {
        return Err("Arsip rilis tidak berisi file biner greenprofiler / gp.".to_string());
    }

    println!(
        "[GreenProfiler] Pembaruan selesai! Green Profiler kini pada versi v{}.",
        latest_ver
    );
    println!("            Jalankan 'gp version' untuk memastikan.");
    Ok(())
}

fn replace_binary(src: &Path, dst: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // Windows allows renaming a currently running .exe, then placing the new .exe in its place.
        let backup = dst.with_extension("exe.old");
        if backup.exists() {
            let _ = fs::remove_file(&backup);
        }
        if dst.exists() {
            fs::rename(dst, &backup).map_err(|e| {
                format!(
                    "Gagal memindahkan biner lama '{}' (coba jalankan terminal sebagai Administrator jika berada di folder sistem): {}",
                    dst.display(),
                    e
                )
            })?;
        }
        if let Err(e) = fs::copy(src, dst) {
            // Rollback if copy fails
            let _ = fs::rename(&backup, dst);
            return Err(format!("Gagal menyalin biner baru ke '{}': {}", dst.display(), e));
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let staged = dst.with_extension("new");
        fs::copy(src, &staged)
            .map_err(|e| format!("Gagal menyalin biner baru ke '{}': {}", staged.display(), e))?;
        let mut perms = fs::metadata(&staged)
            .map_err(|e| format!("Gagal membaca metadata izin: {}", e))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&staged, perms)
            .map_err(|e| format!("Gagal mengatur izin eksekusi: {}", e))?;
        fs::rename(&staged, dst)
            .map_err(|e| format!("Gagal mengganti biner '{}' (coba dengan sudo bila perlu): {}", dst.display(), e))?;
        Ok(())
    }
}
