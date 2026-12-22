pub const TIMEOUT: u64 = 30;
pub const CPU_THRESHOLD: f64 = 5.0;
pub const NETWORK_THRESHOLD: u64 = 10_000;

pub const DRY_RUN: bool = true;

pub const NETWORK_INTERFACE: &str = "enp12s0"; // A changer si passage en ethernet wlp3s0
pub const DISKS: &[&str] = &["sda"]; // A changer si ajout de disques

pub const PROTECTED_PORTS: &[u16] = &[22, 445, 25565];