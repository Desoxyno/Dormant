mod config;
mod monitor;
mod engine;
mod power;

use std::thread;
use std::time::Duration;

use crate::config::{CPU_THRESHOLD, NETWORK_THRESHOLD};
use crate::engine::{DecisionEngine, PowerDecision};
use crate::monitor::disk::DiskStats;
use crate::monitor::network::NetworkStats;
use crate::power::suspend;

use monitor::cpu::{calculate_cpu_usage, get_cpu_stats, parse_cpu_stats};
use monitor::network::{get_network_stats, calculate_network_usage};
use monitor::disk::{get_disk_stats, calculate_disk_usage, is_disk_idle};
use monitor::memory::{get_memory_stats, calculate_memory_usage};
use monitor::connections::{get_tcp_connections, has_active_connections};

fn run(engine : &mut DecisionEngine, cpu_previous_stats: &mut Vec<u64>, network_previous_stats: &mut NetworkStats, disks_previous_stats: &mut Vec<DiskStats>) -> Result<(), Box<dyn std::error::Error>> {
    let decision: PowerDecision;
        
    let cpu_stats = get_cpu_stats()?;
    let cpu_current_stats = parse_cpu_stats(&cpu_stats)?;
    let cpu_usage = calculate_cpu_usage(&cpu_previous_stats, &cpu_current_stats);

    let network_current_stats = get_network_stats()?;
    let network_usage = calculate_network_usage(&network_previous_stats, &network_current_stats);

    let disks_current_stats = get_disk_stats()?;
    let disks_usage = calculate_disk_usage(&disks_previous_stats, &disks_current_stats);

    let memory_stats = get_memory_stats()?;
    let memory_usage = calculate_memory_usage(&memory_stats).ok_or("Failed to calculate memory usage: invalid or inconsistent memory statistics.")?;

    let tcp_connections = get_tcp_connections()?;
    let connections_active = has_active_connections(&tcp_connections);
        
    *cpu_previous_stats = cpu_current_stats;
    *network_previous_stats = network_current_stats;
    *disks_previous_stats = disks_current_stats;

    match (cpu_usage, network_usage, disks_usage) {
        (Some(cpu_usage), Some(network_usage), Some(disks_usage)) => {
            let total_network_usage = network_usage.rx_bytes.checked_add(network_usage.tx_bytes).ok_or_else(|| {
                tracing::error!("Network usage counter overflow");
                "Network usage counter overflow"
            })?;

            decision = engine.update(cpu_usage < CPU_THRESHOLD && total_network_usage < NETWORK_THRESHOLD && is_disk_idle(&disks_usage) && !connections_active);

            tracing::debug!("Cpu usage : {cpu_usage:.2}%");
            tracing::debug!("Ram used : {:.2}% | {}, Swap used : {:.2} | {}", memory_usage.ram_percentage, memory_usage.ram_used, memory_usage.swap_percentage, memory_usage.swap_used);
            tracing::debug!("Network bytes received + transmitted : {}", total_network_usage);

            for disk in disks_usage {
                tracing::debug!("{}, bytes read : {}, bytes written : {}, ios in progress : {}", disk.name, disk.bytes_read, disk.bytes_written, disk.io_in_progress);
            }

            if connections_active {
                tracing::debug!("A connection prevent the server from going to sleep")
            }
        },
        _ => decision = engine.update(false),
    }

    tracing::debug!("Inactivity counter : {}", engine.get_inactivity());

    match decision {
        PowerDecision::StayAwake => Ok(()),
        PowerDecision::Suspend => {
            let _ = suspend().map_err(|error| {
                tracing::error!("{}", error);
                error
            });

            engine.reset();

            Ok(())
        }
    }
}

fn manage_arguments() -> Option<&'static str> {
    let mut args_iterator = std::env::args();

    match args_iterator.nth(1) {
    Some(argument) => {
        if argument == "--version" {
            return Some(env!("CARGO_PKG_VERSION"));
        }
        else {
            tracing::warn!("Argument inconnu");
            return None;
        }
    }
    None => {
        return None;
    }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    if let Some(version) = manage_arguments() {
        println!("{}", version);
        return Ok(())
    };

    tracing_subscriber::fmt()
    .with_max_level(tracing::Level::INFO)
    .init();

    tracing::info!("Dormant was succesfully initialized");

    let mut engine = DecisionEngine::new();

    let mut cpu_previous_stats: Vec<u64> = parse_cpu_stats(&get_cpu_stats()?)?;
    let mut network_previous_stats: NetworkStats = get_network_stats()?;
    let mut disks_previous_stats: Vec<DiskStats> = get_disk_stats()?;

    loop {
        thread::sleep(Duration::from_secs(1));

        let _ = run(&mut engine, &mut cpu_previous_stats, &mut network_previous_stats, &mut disks_previous_stats);

    }

}


