pub fn get_cpu_stats() -> Result<String, std::io::Error> {
    let stats = std::fs::read_to_string("/proc/stat")?;

    let line = match stats.lines().next() {
        Some(line) => line.to_string(),
        None => return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Le fichier est vide"
        )),
    };

    return Ok(line);
}

pub fn parse_cpu_stats(content: &str) -> Result<Vec<u64>, std::num::ParseIntError> {
    let mut counters: Vec<u64> = Vec::new();

    let spaced_numbers = content.split_whitespace().skip(1);

    for number in spaced_numbers {
        counters.push(number.parse::<u64>()?);
    }

    Ok(counters)
}

pub fn calculate_cpu_usage(previous: &[u64], current: &[u64]) -> Option<f64> {

    if current.len() < 8 || previous.len() < 8 {
        return None;
    }
    
    let current_total = current.iter().take(8).sum::<u64>();
    let previous_total = previous.iter().take(8).sum::<u64>();

    let current_idle = current[3] + current[4];
    let previous_idle = previous[3] + previous[4];

    let delta_total = current_total.checked_sub(previous_total)?;

    let delta_idle = current_idle.checked_sub(previous_idle)?;

    if delta_total == 0 || delta_idle > delta_total {
        return None
    }

    let usage = ((delta_total as f64 - delta_idle as f64) / delta_total as f64) * 100.0;

    return Some(usage);
}