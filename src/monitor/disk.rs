use crate::config::DISKS;

pub struct DiskStats {
    pub name: String,
    pub sectors_read: u64,
    pub sectors_written: u64,
    pub io_in_progress: u64,
}

pub struct DiskUsage {
    pub name: String,
    pub bytes_read: u64,
    pub bytes_written: u64,
    pub io_in_progress: u64,
}

pub fn get_disk_stats() -> Result<Vec<DiskStats>, Box<dyn std::error::Error>> {
    let stats = std::fs::read_to_string("/proc/diskstats")?;

    let mut disks_stats: Vec<DiskStats> = Vec::new();

    for line in stats.lines() {
        let line_hints: Vec<_> = line.split_whitespace().collect();
        if line_hints.len() < 12 {
            return Err("Line too short".into());
        }
        if DISKS.contains(&line_hints[2]) {
            disks_stats.push(DiskStats {name : line_hints[2].to_string(), sectors_read : line_hints[5].parse::<u64>()?, sectors_written : line_hints[9].parse::<u64>()?, io_in_progress : line_hints[11].parse::<u64>()?});
        }

    }

    if disks_stats.len() == DISKS.len() {
        Ok(disks_stats)
    }

    else {
        Err("A disk wasn't found".into())
    }

}

pub fn calculate_disk_usage(previous: &[DiskStats], current: &[DiskStats]) -> Option<Vec<DiskUsage>> {
    let mut usages: Vec<DiskUsage> = Vec::new();

    for curr_disk in current {
        let prev_disk = previous.iter().find(|prev_disk| prev_disk.name == curr_disk.name)?;

        let delta_sr = curr_disk.sectors_read.checked_sub(prev_disk.sectors_read)?.checked_mul(512)?; // en octet
        let delta_sw = curr_disk.sectors_written.checked_sub(prev_disk.sectors_written)?.checked_mul(512)?; // en octet

        usages.push(DiskUsage { name: curr_disk.name.clone(), bytes_read: delta_sr, bytes_written: delta_sw, io_in_progress: curr_disk.io_in_progress });
    }

    Some(usages)
}

pub fn is_disk_idle(usages: &[DiskUsage]) -> bool {
    if usages.is_empty() {
        return false
    }
    else {
        return usages.iter().all(|usage| usage.bytes_read == 0 && usage.bytes_written == 0 && usage.io_in_progress == 0)
    }
    
}