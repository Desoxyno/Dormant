mod downloader;
mod installer;
mod config;
mod checks;

use std::{fs::{remove_dir_all, remove_file}, path::Path};

use checks::{check_sha256, is_update_available};
use downloader::{get_version_dormant, fetch_latest_release, download_binaries};
use installer::{backup_current_daemon, extract_binaries, install_new_daemon, prepare_install, rollback_install};

use config::Release;

use crate::checks::{is_service_active, start_service, stop_service};

fn main() {

    tracing_subscriber::fmt()
    .with_max_level(tracing::Level::INFO)
    .init();

    tracing::info!("Dormant Updater v0.1.0");

    if let Err(error) = run() {
        tracing::error!("{}", error);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // let local_version = get_version_dormant()?;

    let local_version = get_version_dormant()?;

    let remote_release: Release = fetch_latest_release()?;

    let remote_version = &remote_release.tag_name;

    let file_path = "/tmp/dormant_temp/dormant-linux-x86_64.tar.gz";

    if is_update_available(&local_version, remote_version)? {
        tracing::info!("An update is available");

        if Path::new("/tmp/dormant_temp").try_exists()? {
            remove_dir_all("/tmp/dormant_temp")?;
        }

        std::fs::create_dir_all("/tmp/dormant_temp")?;

        download_binaries(&remote_release, file_path)?;

        if check_sha256(&remote_release, file_path)? {
            extract_binaries(file_path)?;

            prepare_install()?;
            
            backup_current_daemon()?;

            if is_service_active()? {
                stop_service()?;
            }

            match install_new_daemon() {
                Ok(()) => {
                    tracing::info!("Installation successful");
                    
                    start_service()?;

                    if !is_service_active()? {
                        rollback_install()?;
                        return Err(std::io::Error::other("Dormant service failed to start").into());
                    }

                    remove_dir_all("/tmp/dormant_temp/")?;
                    remove_file("/opt/dormant/bin/dormant.backup")?;
                }
                Err(error) => {
                    tracing::error!("Installation failed: {}", error);
                    tracing::error!("Rollback to previous version");
                    rollback_install()?;
                    start_service()?;
                }
            }

        }
        else {
            remove_dir_all("/tmp/dormant_temp/")?;
            return Err(std::io::Error::other("SHA-256 verification failed").into());

        }
    }
    else {
        tracing::info!("Dormant is already up-to-date");

    }

    Ok(())
}