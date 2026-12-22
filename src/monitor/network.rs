use crate::config::NETWORK_INTERFACE;

pub struct NetworkStats {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

pub fn get_network_stats() -> Result<NetworkStats, Box<dyn std::error::Error>> {
    let stats = std::fs::read_to_string("/proc/net/dev")?;

    let mut network_stat = NetworkStats {rx_bytes : 0, tx_bytes : 0};

    for element in stats.lines().skip(2) {
        if element.trim_start().starts_with(NETWORK_INTERFACE) {
            let line_hints: Vec<&str> = element.split_whitespace().collect();
            if line_hints.len() < 10 {
                return Err("Invalid network statistics".into());
            }
            network_stat.rx_bytes = line_hints[1].parse::<u64>()?;
            network_stat.tx_bytes = line_hints[9].parse::<u64>()?;

            return Ok(network_stat);
        }
    }

    return Err("Interface nowhere to be found".into());
    
}

pub fn calculate_network_usage(previous: &NetworkStats, current: &NetworkStats) -> Option<NetworkStats> {
    let delta_rx = current.rx_bytes.checked_sub(previous.rx_bytes)?;
    let delta_tx = current.tx_bytes.checked_sub(previous.tx_bytes)?;

    return Some(NetworkStats {rx_bytes : delta_rx, tx_bytes : delta_tx})
}