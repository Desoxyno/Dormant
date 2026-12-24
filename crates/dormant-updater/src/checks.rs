use semver::Version;
use sha256::try_digest;

use crate::config::Release;

use std::path::Path;

pub fn stop_service() -> Result<(), Box<dyn std::error::Error>> {
    let mut stop = std::process::Command::new("systemctl");

    stop.args(["stop", "dormant.service"]);

    let status = stop.status()?;

    if status.success() {
        tracing::info!("Succesfully stopped the service");
        Ok(())
    }
    else {
        Err("Failed to stop the service".into())
    }

    
}

pub fn start_service() -> Result<(), Box<dyn std::error::Error>> {
    let mut start = std::process::Command::new("systemctl");

    start.args(["start", "dormant.service"]);

    let status = start.status()?;

    if status.success() {
        tracing::info!("Succesfully started the service");
        Ok(())
    }
    else {
        Err("Failed to start the service".into())
    }
}

pub fn is_service_active() -> Result<bool, Box<dyn std::error::Error>> {

    let mut check = std::process::Command::new("systemctl");

    check.args(["is-active", "dormant.service"]);

    let cmd_output = check.output()?.status.code().ok_or("Failed to fetch command output")?;

    Ok(cmd_output == 0)

}

pub fn check_sha256(release : &Release, file_path : &str) -> Result<bool, Box<dyn std::error::Error>> {
    let file_sha256 = Path::new(file_path);

    let file_value = try_digest(file_sha256)?;

    let checksum_value = release.assets.iter().find(|asset| {
        asset.name == "dormant-linux-x86_64.tar.gz"
    }).ok_or_else(|| std::io::Error::other("Asset not found"))?.digest.strip_prefix("sha256:").ok_or_else(|| std::io::Error::other("Failed striping prefix"))?;

    tracing::info!("New dormant daemon is not corrupted");
    Ok(file_value == checksum_value)
}

pub fn is_update_available(local_version : &str, remote_version : &str) -> Result<bool, Box<dyn std::error::Error>> {
    let local_version_cleaned = Version::parse(local_version.strip_prefix("v").unwrap_or(&local_version));
    let remote_version_cleaned = Version::parse(remote_version.strip_prefix("v").unwrap_or(&remote_version));

    return Ok(remote_version_cleaned? > local_version_cleaned?)
}