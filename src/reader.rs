use std::{fs, io};

#[derive(Default)]
pub struct MemStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub shared: u64,
    pub cache: u64,
    pub available: u64,

    pub total_swap: u64,
    pub used_swap: u64,
    pub free_swap: u64,
}

pub fn read_mem() -> Result<MemStats, io::Error> {
    let content: String = fs::read_to_string("/proc/meminfo")?;
    if content.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Empty meminfo",
        ));
    }

    let mut stats = MemStats::default();
    let mut buffers = 0;
    let mut cached = 0;
    let mut sreclaimable = 0;

    for line in content.lines() {
        let mut parts = line.split_whitespace();

        let keys = match parts.next() {
            Some(k) => k.trim_end_matches(':'),
            None => continue,
        };

        let value_kb: u64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let value_bytes = value_kb * 1024;

        match keys {
            "MemTotal" => stats.total = value_bytes,
            "MemFree" => stats.free = value_bytes,
            "MemAvailable" => stats.available = value_bytes,
            "Buffers" => buffers = value_bytes,
            "Cached" => cached = value_bytes,
            "SReclaimable" => sreclaimable = value_bytes,
            "Shmem" => stats.shared = value_bytes,
            "SwapTotal" => stats.total_swap = value_bytes,
            "SwapFree" => stats.free_swap = value_bytes,
            _ => {}
        }
    }

    let cache = buffers + cached + sreclaimable;
    let used = stats.total - stats.available;
    let swap_used = stats.total_swap - stats.free_swap;

    Ok(MemStats {
        total: stats.total,
        used,
        free: stats.free,
        shared: stats.shared,
        cache: cache,
        available: stats.available,
        total_swap: stats.total_swap,
        used_swap: swap_used,
        free_swap: stats.free_swap,
    })
}
