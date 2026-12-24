#[derive(serde::Deserialize)]
pub struct Release {
    pub tag_name : String,
    pub assets : Vec<Asset>
}

#[derive(serde::Deserialize)]
pub struct Asset {
    pub name : String,
    pub browser_download_url : String,
    pub digest : String
}