use std::io::{stdout, Write};

use curl::easy::Easy;

pub fn check_updates() {
    let mut easy = Easy::new();
    let mut headers: curl::easy::List = curl::easy::List::new();

    let _ = headers.append("User-Agent: Dormant-Updater");
    let _ = headers.append("Accept: application/vnd.github+json");

    easy.url("https://api.github.com/repos/Desoxyno/Dormant/releases/latest").unwrap();

    let _ = easy.http_headers(headers);

    easy.write_function(|data| {
    stdout().write_all(data).unwrap();
    Ok(data.len())
    }).unwrap();

    easy.perform().unwrap();

    println!("Code HTTP : {:?}" , easy.response_code());

    return;
}