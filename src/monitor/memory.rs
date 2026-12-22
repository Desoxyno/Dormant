#[derive(Default)]
pub struct MemoryStats {
    pub mem_total: u64,
    pub mem_available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

pub struct MemoryUsage {
    pub ram_percentage: f64,
    pub swap_percentage: f64,
    pub ram_used: u64,
    pub swap_used: u64,
}

pub fn get_memory_stats() -> Result<MemoryStats, Box<dyn std::error::Error>> {
    let stats = std::fs::read_to_string("/proc/meminfo")?;

    let mut memory_stats = MemoryStats::default();

    for line in stats.lines() {
        let line_hints: Vec<_> = line.split_whitespace().collect();

        if line_hints.len() < 2 {
            continue;
        }

        match line_hints[0] {
            "MemTotal:" => {
                memory_stats.mem_total = line_hints[1].parse::<u64>()?;
            }
            "MemAvailable:" => {
                memory_stats.mem_available = line_hints[1].parse::<u64>()?;
            }
            "SwapTotal:" => {
                memory_stats.swap_total = line_hints[1].parse::<u64>()?;
            }
            "SwapFree:" => {
                memory_stats.swap_free = line_hints[1].parse::<u64>()?;
            }
            _ => (),
        }
    }

    return Ok(memory_stats)
}

pub fn calculate_memory_usage(stats: &MemoryStats) -> Option<MemoryUsage> {
    if stats.mem_total == 0 {
        return None;
    }

    let ram_used = stats.mem_total.checked_sub(stats.mem_available)?;
    let swap_used = stats.swap_total.checked_sub(stats.swap_free)?;

    let ram_percentage = (ram_used as f64 / stats.mem_total as f64) * 100.0;

    let swap_percentage = if stats.swap_total == 0 {
        0.0
    }
    else {
        (swap_used as f64 / stats.swap_total as f64) * 100.0
    };

    return Some(MemoryUsage {ram_used, ram_percentage, swap_percentage, swap_used})
    
}