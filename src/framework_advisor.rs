//! Framework Benchmark & Migration Advisor berbasis Hukum Amdahl (Amdahl's Law)
//! dan koefisien benchmark terbuka (TechEmpower Round 22 & JS Framework Benchmark).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkProjection {
    pub layer: String,
    pub framework_name: String,
    pub runtime_model: String,
    pub is_current: bool,
    pub fw_speedup_factor: f64,
    pub projected_energy_j_per_req: f64,
    pub projected_cpu_ms_per_req: f64,
    pub energy_saving_pct: f64,
    pub projected_max_users_80pct: u64,
    pub projected_monthly_kwh_1k_users: f64,
    pub recommendation_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkComparisonReport {
    pub detected_backend: String,
    pub detected_frontend: String,
    pub methodology: String,
    pub baseline_energy_j_per_req: f64,
    pub baseline_cpu_ms_per_req: f64,
    pub baseline_max_users_80pct: u64,
    pub framework_tax_share_pct: f64,
    pub app_logic_share_pct: f64,
    pub backend_comparisons: Vec<FrameworkProjection>,
    pub frontend_comparisons: Vec<FrameworkProjection>,
    pub primary_advice: Vec<String>,
}

pub struct FrameworkAdvisor;

impl FrameworkAdvisor {
    pub fn analyze(audit_data: &Value, sim_data: &Value) -> FrameworkComparisonReport {
        let base_energy = sim_data["baseline_energy_j_per_req"]
            .as_f64()
            .filter(|v| *v > 0.0)
            .unwrap_or(0.25);
        let base_cpu_s = sim_data["baseline_cpu_s_per_req"]
            .as_f64()
            .filter(|v| *v > 0.0)
            .unwrap_or(0.020);
        let base_cpu_ms = base_cpu_s * 1000.0;
        let base_max_users = sim_data["max_concurrent_users_80pct"].as_u64().unwrap_or(500);
        let cores = sim_data["cpu_cores"].as_u64().unwrap_or(8).max(1);
        let rpu = sim_data["requests_per_user"].as_u64().unwrap_or(10).max(1) as f64;
        let window_sec = sim_data["concurrency_window_sec"]
            .as_f64()
            .unwrap_or(60.0)
            .max(1.0);
        let peak_hours = sim_data["peak_hours_per_day"].as_f64().unwrap_or(8.0).max(1.0);

        let avg_ccn = audit_data["overview"]["average_ccn_per_file"]
            .as_f64()
            .or_else(|| audit_data["code_quality"]["overview"]["average_ccn_per_file"].as_f64())
            .unwrap_or(12.0);

        // Dekomposisi Hukum Amdahl berbasis kompleksitas kode aktual proyek (CCN):
        // Semakin tinggi CCN bisnis, semakin besar porsi intrinsik logika aplikasi (f_logic).
        let logic_share = (0.25 + (avg_ccn / 45.0).min(0.45)).clamp(0.25, 0.70);
        let fw_share = 1.0 - logic_share;

        let (detected_be, detected_fe) = detect_stack_names(audit_data);

        // Koefisien referensi: TechEmpower Web Framework Benchmark Round 22 & Laravel Octane Benchmark
        let backend_specs: Vec<(&str, &str, f64, f64, &str)> = vec![
            (
                "Laravel (PHP Userland)",
                "PHP-FPM / Zend VM (Cold Bootstrap)",
                1.0,
                1.0,
                "Baseline penuh fitur MVC/Eloquent; memiliki bootstrap tax tertinggi per request.",
            ),
            (
                "Laravel Octane (FrankenPHP / Swoole)",
                "Persistent In-Memory Worker",
                2.5,
                1.0,
                "Zero-rewrite: bootstrap 1x di RAM, memangkas ~60% framework overhead tanpa ganti bahasa.",
            ),
            (
                "Phalcon PHP (C-Extension)",
                "Compiled C-Extension MVC + Zephir",
                3.6,
                1.0,
                "Rekomendasi Green Full-MVC PHP: router, DI, & ORM berjalan di level C (TechEmpower ~3.6x).",
            ),
            (
                "Yaf (PECL C-Extension)",
                "Ultra-Light Native C-Extension",
                5.8,
                1.0,
                "Rekomendasi High-Throughput PHP API: overhead framework nyaris nol (<0.5ms).",
            ),
            (
                "Go (Fiber / Gin) / Rust (Axum)",
                "AOT Native Binary (Multi-threaded)",
                10.0,
                4.5,
                "Rekomendasi Offload Ekstrem: eksekusi native penuh baik framework maupun logika bisnis.",
            ),
        ];

        // Koefisien referensi: Krausest JS Framework Benchmark & Bundle Hydration Cost
        let frontend_specs: Vec<(&str, &str, f64, f64, &str)> = vec![
            (
                "Next.js (App Router SSR)",
                "Node.js SSR + React Virtual DOM Hydration",
                1.0,
                1.0,
                "Baseline SSR + Hydration; optimal untuk SEO publik, namun paling berat di CPU server & client.",
            ),
            (
                "React.js (Pure SPA / Vite)",
                "Client-Side Virtual DOM (Tanpa SSR Node.js)",
                1.55,
                1.0,
                "Menghapus 100% beban CPU Node.js SSR di server; cocok untuk dashboard internal non-SEO.",
            ),
            (
                "Svelte / SolidJS",
                "Compiled Fine-Grained Reactivity",
                2.4,
                1.25,
                "Komponen dikompilasi tanpa Virtual DOM runtime; memangkas biaya diffing di browser.",
            ),
            (
                "CrootJS (croot.js.org)",
                "Zero-Dependency Native ES6+ Direct DOM",
                4.2,
                1.4,
                "Rekomendasi Ultra-Green Frontend: 0 Virtual DOM, 0 bundler overhead, hemat energi client & baterai.",
            ),
        ];

        let be_projections = build_projections(
            "Backend",
            &detected_be,
            &backend_specs,
            fw_share,
            logic_share,
            base_energy,
            base_cpu_ms,
            cores,
            rpu,
            window_sec,
            peak_hours,
        );
        let fe_projections = build_projections(
            "Frontend",
            &detected_fe,
            &frontend_specs,
            fw_share * 0.65,
            1.0 - (fw_share * 0.65),
            base_energy,
            base_cpu_ms,
            cores,
            rpu,
            window_sec,
            peak_hours,
        );

        let primary_advice = vec![
            format!(
                "Dekomposisi Beban Proyek (Hukum Amdahl, Avg CCN {:.2}): {:.1}% berasal dari Framework Overhead dan {:.1}% dari Logika Bisnis Intrinsik.",
                avg_ccn,
                fw_share * 100.0,
                logic_share * 100.0
            ),
            "Jalur Cepat PHP (Tanpa Rewrite): Aktifkan Laravel Octane (FrankenPHP) + kompilasi fungsi hot-loop ke Native PHP Extension (ext-php-rs).".to_string(),
            "Migrasi Green Ekosistem PHP: Gunakan Phalcon PHP (full MVC/ORM di C) atau Yaf (micro-API di C) untuk memangkas framework bootstrap tax hingga 60%-82%.".to_string(),
            "Migrasi Green Frontend: Untuk modul portal/formulir yang tidak membutuhkan SSR publik, pertimbangkan CrootJS (https://croot.js.org/) atau React SPA untuk mengeliminasi beban Node.js SSR & Virtual DOM.".to_string(),
        ];

        FrameworkComparisonReport {
            detected_backend: detected_be,
            detected_frontend: detected_fe,
            methodology: "Amdahl's Law Decomposition (TechEmpower Round 22 & Krausest JS Benchmark)".to_string(),
            baseline_energy_j_per_req: round4(base_energy),
            baseline_cpu_ms_per_req: round2(base_cpu_ms),
            baseline_max_users_80pct: base_max_users,
            framework_tax_share_pct: round1(fw_share * 100.0),
            app_logic_share_pct: round1(logic_share * 100.0),
            backend_comparisons: be_projections,
            frontend_comparisons: fe_projections,
            primary_advice,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_projections(
    layer: &str,
    detected_current: &str,
    specs: &[(&str, &str, f64, f64, &str)],
    fw_share: f64,
    logic_share: f64,
    base_energy: f64,
    base_cpu_ms: f64,
    cores: u64,
    rpu: f64,
    window_sec: f64,
    peak_hours: f64,
) -> Vec<FrameworkProjection> {
    let windows_per_day = (peak_hours * 3600.0) / window_sec;
    specs
        .iter()
        .map(|(name, runtime, s_fw, s_logic, note)| {
            // Rumus Hukum Amdahl: T_new = T_base * (f_fw / S_fw + f_logic / S_logic)
            let amdahl_ratio = (fw_share / s_fw) + (logic_share / s_logic);
            let proj_e = base_energy * amdahl_ratio;
            let proj_cpu_ms = base_cpu_ms * amdahl_ratio;
            let saving_pct = ((1.0 - amdahl_ratio) * 100.0).max(0.0);

            let proj_cpu_s = (proj_cpu_ms / 1000.0).max(0.0001);
            let max_rps = (cores as f64 * 0.80) / proj_cpu_s;
            let max_users = ((max_rps * window_sec) / rpu).floor() as u64;

            let burst_1k_j = 1000.0 * rpu * proj_e;
            let monthly_kwh_1k = ((burst_1k_j * windows_per_day) / 3_600_000.0) * 30.0;

            let is_current = name
                .to_lowercase()
                .contains(&detected_current.to_lowercase());

            FrameworkProjection {
                layer: layer.to_string(),
                framework_name: (*name).to_string(),
                runtime_model: (*runtime).to_string(),
                is_current,
                fw_speedup_factor: *s_fw,
                projected_energy_j_per_req: round4(proj_e),
                projected_cpu_ms_per_req: round2(proj_cpu_ms),
                energy_saving_pct: round1(saving_pct),
                projected_max_users_80pct: max_users,
                projected_monthly_kwh_1k_users: round3(monthly_kwh_1k),
                recommendation_note: (*note).to_string(),
            }
        })
        .collect()
}

fn detect_stack_names(audit_data: &Value) -> (String, String) {
    let langs = audit_data["overview"]["language_breakdown"]
        .as_array()
        .or_else(|| audit_data["code_quality"]["overview"]["language_breakdown"].as_array());
    let mut has_php = false;
    let mut has_ts = false;
    if let Some(arr) = langs {
        for item in arr {
            let l = item["language"].as_str().unwrap_or("");
            if l == "php" {
                has_php = true;
            }
            if l == "typescript" || l == "javascript" {
                has_ts = true;
            }
        }
    }
    let be = if has_php { "Laravel" } else { "Go" };
    let fe = if has_ts { "Next.js" } else { "React.js" };
    (be.to_string(), fe.to_string())
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}
fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}
