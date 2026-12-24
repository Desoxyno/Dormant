use crate::config::Release;
use curl::{easy::{Easy}};
use std::{fs::File, io::Write};

pub fn download_binaries(release : &Release, destination : &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut easy = Easy::new();
    let mut headers: curl::easy::List = curl::easy::List::new();

    headers.append("User-Agent: Dormant-Updater")?;
    headers.append("Accept: application/vnd.github+json")?;

    easy.http_headers(headers)?;

    let asset = release.assets.iter()
    .find(|asset| asset.name == "dormant-linux-x86_64.tar.gz")
    .ok_or_else(|| std::io::Error::other("Asset not found"))?;

    easy.url(&asset.browser_download_url)?;

    easy.follow_location(true)?;

    let mut new_file = File::create_new(destination)?;

    let mut write_error: Option<std::io::Error> = None;

    let transfer_result = {
        let mut transfer = easy.transfer();

        transfer.write_function(|data| {
            match new_file.write_all(data) {
                Ok(()) => Ok(data.len()),
                Err(error) => {
                    write_error = Some(error);
                    Ok(0)
                }
            }
        })?;

        transfer.perform()
    };

    if let Some(error) = write_error {
        return Err(Box::new(error));
    }

    transfer_result?;

    let status = easy.response_code()?;

    if (200..300).contains(&status) {
        tracing::info!("Code HTTP : {:?}" , status);

        tracing::info!("Succesfully downloaded binaries");
        Ok(())
    }
    else {
        return Err(format!("HTTP error: {status}").into());
    }
}

pub fn fetch_latest_release() -> Result<Release, Box<dyn std::error::Error>>{
    let mut easy = Easy::new();
    let mut headers: curl::easy::List = curl::easy::List::new();

    headers.append("User-Agent: Dormant-Updater")?;
    headers.append("Accept: application/vnd.github+json")?;

    easy.url("https://api.github.com/repos/Desoxyno/Dormant/releases/latest")?;

    easy.http_headers(headers)?;

    let mut data_json: Vec<u8> = Vec::new();

    {
        let mut transfer = easy.transfer();

        transfer.write_function(|data| {
            data_json.extend_from_slice(data);
            Ok(data.len())
        })?;

        transfer.perform()?;
    }

    let status = easy.response_code()?;

    if (200..300).contains(&status) {
        tracing::info!("Code HTTP : {:?}" , status);

        let release: Release = serde_json::from_slice(&data_json)?;

        Ok(release)
    }
    else {
        tracing::error!("Code HTTP : {:?}" , status);
        return Err(format!("HTTP error: {status}").into());
    }
    
}

pub fn get_version_dormant() -> Result<String, Box<dyn std::error::Error>> {
    let mut command = std::process::Command::new("/opt/dormant/bin/dormant");
    command.arg("--version");

    let command_output = command.output()?;

    let output_vec = command_output.stdout;
    let status = command_output.status;

    if !status.success() {
        Err(std::io::Error::other("Dormant wasn't able to be launched").into())
    }
    else {
        Ok(String::from_utf8(output_vec)?.trim().to_string())
    }

}