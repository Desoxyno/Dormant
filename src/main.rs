mod config;
mod monitor;
mod engine;
mod power;

use std::thread;
use std::time::Duration;

use std::io::{self, Write};

use crate::config::{CPU_THRESHOLD, NETWORK_THRESHOLD};
use crate::engine::{DecisionEngine, PowerDecision};
use crate::power::suspend;

use monitor::cpu::{calculate_cpu_usage, get_cpu_stats, parse_cpu_stats};
use monitor::network::{get_network_stats, calculate_network_usage};
use monitor::disk::{get_disk_stats, calculate_disk_usage, is_disk_idle};
use monitor::memory::{get_memory_stats, calculate_memory_usage};
use monitor::connections::{get_tcp_connections, has_active_connections};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = DecisionEngine::new();

    let mut cpu_previous_stats = parse_cpu_stats(&get_cpu_stats()?)?;
    let mut network_previous_stats = get_network_stats()?;
    let mut disks_previous_stats = get_disk_stats()?;

    loop {
        thread::sleep(Duration::from_secs(1));
        print!("\x1B[2J\x1B[H");
        io::stdout().flush()?;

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
        
        cpu_previous_stats = cpu_current_stats;
        network_previous_stats = network_current_stats;
        disks_previous_stats = disks_current_stats;

        match (cpu_usage, network_usage, disks_usage) {
            (Some(cpu_usage), Some(network_usage), Some(disks_usage)) => {
                let total_network_usage = network_usage.rx_bytes.checked_add(network_usage.tx_bytes).ok_or("Error while adding network usage rx bytes et tx bytes")?;

                decision = engine.update(cpu_usage < CPU_THRESHOLD && total_network_usage < NETWORK_THRESHOLD && is_disk_idle(&disks_usage) && !connections_active);

                println!("Cpu usage : {cpu_usage:.2}%");
                println!("Ram used : {:.2}% | {}, Swap used : {:.2} | {}", memory_usage.ram_percentage, memory_usage.ram_used, memory_usage.swap_percentage, memory_usage.swap_used);
                println!("Network bytes received + transmitted : {}", total_network_usage);

                for disk in disks_usage {
                    println!("{}, bytes read : {}, bytes written : {}, ios in progress : {}", disk.name, disk.bytes_read, disk.bytes_written, disk.io_in_progress);
                }

                if connections_active {
                    println!("A connection prevent the server from going to sleep")
                }
            },
            _ => decision = engine.update(false),
        }

        println!("Inactivity counter : {}", engine.get_inactivity());

        match decision {
            PowerDecision::StayAwake => (),
            PowerDecision::Suspend => {
                suspend()?;
                engine.reset();
            }
        }

    }

}


