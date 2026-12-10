use crate::models::{
    CpuInfo, DeviceInfo, DiskInfo, HardwareUsage, MemoryInfo, ProcessInfo, StatsResponse, SwapInfo,
};
use chrono::{SecondsFormat, Utc};
use std::path::Path;
use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, System,
};

pub fn collect_stats(
    service_name: &str,
    runner_override: Option<&str>,
    process_uptime_sec: u64,
) -> StatsResponse {
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );

    let pid_u32 = std::process::id();
    let pid = Pid::from_u32(pid_u32);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );

    let hostname = System::host_name().unwrap_or_else(|| "unknown".to_string());
    let runner = runner_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| hostname.clone());

    let os_label = match std::env::consts::OS {
        "linux" => "Linux",
        "macos" => "Darwin",
        "windows" => "Windows",
        other => other,
    };
    let kernel = System::kernel_version().unwrap_or_else(|| "unknown".to_string());
    let platform = format!("{os_label} {kernel}");

    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    }
    .to_string();

    let cpus = sys.cpus();
    let first_cpu = cpus.first();
    let load = System::load_average();
    let load_avg = [round2(load.one), round2(load.five), round2(load.fifteen)];

    let cpu = CpuInfo {
        model: first_cpu
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unknown".to_string()),
        cores: cpus.len(),
        speed_mhz: first_cpu.map(|c| c.frequency()).unwrap_or(0),
        load_avg,
        load_avg_readable: format!(
            "{:.2} / {:.2} / {:.2}",
            load_avg[0], load_avg[1], load_avg[2]
        ),
    };

    let mem_total = sys.total_memory();
    let mem_avail = sys.available_memory();
    let mem_used = mem_total.saturating_sub(mem_avail);

    let memory = MemoryInfo {
        total: format_bytes_short(mem_total),
        used: format!(
            "{} ({})",
            format_bytes_short(mem_used),
            format_percent(mem_used, mem_total)
        ),
        available: format_bytes_short(mem_avail),
        total_bytes: mem_total,
        used_bytes: mem_used,
    };

    let swap_total = sys.total_swap();
    let swap_used = sys.used_swap();
    let swap = SwapInfo {
        total: format_bytes_short(swap_total),
        used: format!(
            "{} ({})",
            format_bytes_short(swap_used),
            format_percent(swap_used, swap_total)
        ),
        total_bytes: swap_total,
    };

    let disks = Disks::new_with_refreshed_list();
    let root_disk = disks
        .list()
        .iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .or_else(|| disks.list().iter().max_by_key(|d| d.total_space()));

    let (disk_total, disk_free) = root_disk
        .map(|d| (d.total_space(), d.available_space()))
        .unwrap_or((0, 0));
    let disk_used = disk_total.saturating_sub(disk_free);

    let disk = DiskInfo {
        total: format_bytes_short(disk_total),
        free: format_bytes_short(disk_free),
        used: format!(
            "{} ({})",
            format_bytes_short(disk_used),
            format_percent(disk_used, disk_total)
        ),
        total_bytes: disk_total,
        free_bytes: disk_free,
    };

    let uptime_sec = System::uptime();
    let rss_bytes = sys.process(pid).map(|p| p.memory()).unwrap_or(0);

    let process = ProcessInfo {
        pid: pid_u32,
        rss: format_bytes_short(rss_bytes),
        uptime: format_uptime_id(process_uptime_sec),
        rss_bytes,
    };

    StatsResponse {
        status: true,
        service: service_name.to_string(),
        time: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        device: DeviceInfo {
            hostname,
            platform,
            arch,
            cpu,
            memory,
            swap,
            disk,
            uptime: format_uptime_id(uptime_sec),
            uptime_sec,
            rust: env!("RUSTC_VERSION").to_string(),
            process,
            runner,
        },
    }
}

/// Fast CPU / RAM / Disk usage percentage snapshot for the Admin Server Status card.
pub fn collect_hardware_usage() -> HardwareUsage {
    let sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::nothing().with_cpu_usage())
            .with_memory(MemoryRefreshKind::everything()),
    );

    let cores = sys.cpus().len().max(1) as f64;
    let load_one = System::load_average().one;
    let cpu_from_load = ((load_one / cores) * 100.0).clamp(1.0, 100.0);
    let cpu_usage = sys.global_cpu_usage() as f64;
    let cpu_percent = (if cpu_usage > 0.5 {
        cpu_usage
    } else {
        cpu_from_load
    })
    .round()
    .clamp(1.0, 100.0) as u8;

    let mem_total = sys.total_memory().max(1);
    let mem_used = mem_total.saturating_sub(sys.available_memory());
    let ram_percent = ((mem_used as f64 / mem_total as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8;

    let disks = Disks::new_with_refreshed_list();
    let root_disk = disks
        .list()
        .iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .or_else(|| disks.list().iter().max_by_key(|d| d.total_space()));

    let disk_percent = root_disk
        .map(|d| {
            let total = d.total_space().max(1);
            let used = total.saturating_sub(d.available_space());
            ((used as f64 / total as f64) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8
        })
        .unwrap_or(0);

    HardwareUsage {
        cpu_percent,
        ram_percent,
        disk_percent,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn format_bytes_short(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit_idx])
    }
}

pub fn format_percent(used: u64, total: u64) -> String {
    if total == 0 {
        return "0%".to_string();
    }
    let pct = ((used as f64 / total as f64) * 1000.0).round() / 10.0;
    if (pct.fract()).abs() < f64::EPSILON {
        format!("{:.0}%", pct)
    } else {
        format!("{:.1}%", pct)
    }
}

pub fn format_uptime_id(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    let secs = seconds % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days} hari"));
    }
    if hours > 0 || days > 0 {
        parts.push(format!("{hours} jam"));
    }
    if minutes > 0 || hours > 0 || days > 0 {
        parts.push(format!("{minutes} menit"));
    }

    if parts.is_empty() {
        format!("{secs} detik")
    } else {
        parts.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_uptime_in_indonesian() {
        assert_eq!(format_uptime_id(3_440_211), "39 hari 19 jam 36 menit");
        assert_eq!(format_uptime_id(3_660), "1 jam 1 menit");
        assert_eq!(format_uptime_id(120), "2 menit");
        assert_eq!(format_uptime_id(42), "42 detik");
    }

    #[test]
    fn formats_bytes_and_percent_like_example() {
        assert_eq!(format_bytes_short(7_994_249_216), "7.4 GB");
        assert_eq!(format_bytes_short(3_702_853_632), "3.4 GB");
        assert_eq!(format_percent(3_702_853_632, 7_994_249_216), "46.3%");
        assert_eq!(format_bytes_short(52_721_041_408), "49.1 GB");
        assert_eq!(format_bytes_short(7_659_397_120), "7.1 GB");
        assert_eq!(format_bytes_short(62_246_912), "59.4 MB");
        assert_eq!(format_percent(29, 100), "29%");
    }

    #[test]
    fn collects_valid_stats_json() {
        let stats = collect_stats("test-service", Some("Ren-Dev"), 95);
        assert!(stats.status);
        assert_eq!(stats.service, "test-service");
        assert_eq!(stats.device.runner, "Ren-Dev");
        assert!(stats.device.cpu.cores >= 1);
        assert!(stats.device.memory.total_bytes > 0);
        let serialized = serde_json::to_value(&stats).unwrap();
        assert_eq!(serialized["status"], true);
        assert!(serialized["device"]["cpu"]["load_avg"].is_array());
    }
}
