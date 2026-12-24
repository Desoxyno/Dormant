use std::fs::remove_file;
use std::{fs::metadata, path::Path};
use std::os::unix::fs::PermissionsExt;
use std::{fs::File};
use flate2::{read::GzDecoder};
use tar::Archive;

pub fn rollback_install() -> Result<(), Box<dyn std::error::Error>> {

    let backup_path = "/opt/dormant/bin/dormant.backup";
    let daemon_path = "/opt/dormant/bin/dormant";

   if !std::path::Path::new(backup_path).try_exists()? {
    if std::path::Path::new(daemon_path).try_exists()? {
        remove_file(daemon_path)?;
    }
    
    }
    else {

        std::fs::rename(backup_path, daemon_path)?;
        tracing::info!("Replacement successful");

    }

    Ok(())
}

pub fn install_new_daemon() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::rename("/opt/dormant/bin/.dormant.new", "/opt/dormant/bin/dormant")?;

    let file_meta = metadata("/opt/dormant/bin/dormant")?;

    if file_meta.len() > 0 && file_meta.permissions().mode() & 0o111 != 0 {
        Ok(())
    }
    else {
        Err("File failed passing integrity checks".into())
    }
}

pub fn backup_current_daemon() -> Result<(), Box<dyn std::error::Error>> {
    if Path::new("/opt/dormant/bin/dormant").try_exists()? {
        if Path::new("/opt/dormant/bin/dormant.backup").try_exists()? {
            Err("A backup already exist".into())
        }
        else {
            std::fs::copy("/opt/dormant/bin/dormant", "/opt/dormant/bin/dormant.backup")?;
            Ok(())
        }

    }
    else {
        tracing::info!("No previous install found");
        Ok(())
    }
}

pub fn prepare_install() -> Result<(), Box<dyn std::error::Error>> {
    let new_daemon = Path::new("/opt/dormant/bin/.dormant.new");

    if new_daemon.is_dir() {
        std::fs::remove_dir_all(new_daemon)?;
    }
    else if new_daemon.try_exists()? {
        std::fs::remove_file(new_daemon)?;
    }

    std::fs::copy("/tmp/dormant_temp/staging/bin/dormant", "/opt/dormant/bin/.dormant.new")?;

    let file_metadata = metadata("/opt/dormant/bin/.dormant.new")?;

    let mode = file_metadata.permissions().mode();
    let size = file_metadata.len();

    if size > 0{
        if mode & 0o111 != 0 {
            tracing::info!("Installation succesfully prepared");
            Ok(())
        }
        else {
            Err("File is not executable".into())
        }
    }
    else {
        Err("Metada of the daemon update is empty".into())
    }
    
}

pub fn extract_binaries(path : &str) -> Result<(), Box<dyn std::error::Error>> {

    let destination = "/tmp/dormant_temp/staging";

    std::fs::create_dir_all(destination)?;

    let archive = File::open(path)?;

    let gz_decoder = GzDecoder::new(archive);
    let mut gz_archive = Archive::new(gz_decoder);

    gz_archive.unpack(destination)?;

    if Path::new(destination).join("bin/dormant").is_file() {
        tracing::info!("Dormant archive was succesfully extracted");
        Ok(())
    }
    else {
        Err("Invalid extraction process".into())
    }

}

