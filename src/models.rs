use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use uuid::Uuid;

/// Station information from YAML
#[derive(Debug, Clone, Deserialize)]
pub struct StationInfo {
    #[serde(rename = "stationname")]
    pub station_name: String,
    #[serde(rename = "stationurl")]
    pub station_url: String,
    #[serde(rename = "iconURL", default)]
    pub icon_url: Option<String>,
}

/// Directory/Genre containing stations
#[derive(Debug, Clone, Deserialize)]
pub struct Directory {
    pub name: String,
    pub stations: Vec<StationInfo>,
}

/// Root structure from YAML
#[derive(Debug, Deserialize)]
pub struct MyStations {
    pub my_stations: HashMap<String, Directory>,
}

/// Station data with generated IDs
#[derive(Debug, Clone)]
pub struct StationWithId {
    pub id: String,
    pub name: String,
    pub url: String,
    pub directory: String,
}

/// Application's station data
#[derive(Debug, Clone)]
pub struct StationData {
    pub directories: Vec<Directory>,
    pub stations_by_id: HashMap<String, StationWithId>,
}

impl StationData {
    pub fn from_yaml(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = File::open(path)?;
        let my_stations: MyStations = serde_yaml::from_reader(file)?;
        
        let mut directories = Vec::new();
        let mut stations_by_id = HashMap::new();
        
        for (_, mut directory) in my_stations.my_stations {
            for station in &directory.stations {
                // Generate unique ID for each station
                let id = format!("MY_{}", Uuid::new_v4().to_string().replace("-", "").to_uppercase()[..12].to_string());
                
                stations_by_id.insert(
                    id.clone(),
                    StationWithId {
                        id,
                        name: station.station_name.clone(),
                        url: station.station_url.clone(),
                        directory: directory.name.clone(),
                    },
                );
            }
            directories.push(directory);
        }
        
        Ok(Self {
            directories,
            stations_by_id,
        })
    }
}

// XML Response structures
#[derive(Debug, Serialize)]
#[serde(rename = "ListOfItems")]
pub struct ListOfItems {
    #[serde(rename = "ItemCount")]
    pub item_count: i32,
    #[serde(rename = "Item")]
    pub items: Vec<Item>,
}

#[derive(Debug, Serialize)]
#[serde(rename = "Item")]
pub struct Item {
    #[serde(rename = "ItemType")]
    pub item_type: String,
    
    // Directory fields
    #[serde(rename = "Title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "UrlDir", skip_serializing_if = "Option::is_none")]
    pub url_dir: Option<String>,
    #[serde(rename = "UrlDirBackUp", skip_serializing_if = "Option::is_none")]
    pub url_dir_backup: Option<String>,
    #[serde(rename = "DirCount", skip_serializing_if = "Option::is_none")]
    pub dir_count: Option<i32>,
    
    // Station fields
    #[serde(rename = "StationId", skip_serializing_if = "Option::is_none")]
    pub station_id: Option<String>,
    #[serde(rename = "StationName", skip_serializing_if = "Option::is_none")]
    pub station_name: Option<String>,
    #[serde(rename = "StationUrl", skip_serializing_if = "Option::is_none")]
    pub station_url: Option<String>,
    #[serde(rename = "StationDesc", skip_serializing_if = "Option::is_none")]
    pub station_desc: Option<String>,
    #[serde(rename = "Logo", skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    #[serde(rename = "StationFormat", skip_serializing_if = "Option::is_none")]
    pub station_format: Option<String>,
    #[serde(rename = "StationLocation", skip_serializing_if = "Option::is_none")]
    pub station_location: Option<String>,
    #[serde(rename = "StationBandWidth", skip_serializing_if = "Option::is_none")]
    pub station_bandwidth: Option<String>,
    #[serde(rename = "StationMime", skip_serializing_if = "Option::is_none")]
    pub station_mime: Option<String>,
    #[serde(rename = "Relia", skip_serializing_if = "Option::is_none")]
    pub relia: Option<String>,
    #[serde(rename = "Bookmark", skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
    
    // Display field
    #[serde(rename = "Display", skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

impl Item {
    pub fn directory(title: String, url_dir: String, dir_count: i32) -> Self {
        Self {
            item_type: "Dir".to_string(),
            title: Some(title),
            url_dir: Some(url_dir.clone()),
            url_dir_backup: Some(url_dir),
            dir_count: Some(dir_count),
            station_id: None,
            station_name: None,
            station_url: None,
            station_desc: None,
            logo: None,
            station_format: None,
            station_location: None,
            station_bandwidth: None,
            station_mime: None,
            relia: None,
            bookmark: None,
            display: None,
        }
    }
    
    pub fn station(
        id: String,
        name: String,
        url: String,
        directory: String,
        base_url: String,
    ) -> Self {
        Self {
            item_type: "Station".to_string(),
            title: None,
            url_dir: None,
            url_dir_backup: None,
            dir_count: None,
            station_id: Some(id.clone()),
            station_name: Some(name),
            station_url: Some(url),
            station_desc: Some(directory.clone()),
            logo: Some(format!("{}/icon?id={}", base_url, id)),
            station_format: Some(directory),
            station_location: Some(" ".to_string()),
            station_bandwidth: Some(" ".to_string()),
            station_mime: Some(" ".to_string()),
            relia: Some("3".to_string()),
            bookmark: Some(" ".to_string()),
            display: None,
        }
    }
    
    pub fn display(message: String) -> Self {
        Self {
            item_type: "Display".to_string(),
            title: None,
            url_dir: None,
            url_dir_backup: None,
            dir_count: None,
            station_id: None,
            station_name: None,
            station_url: None,
            station_desc: None,
            logo: None,
            station_format: None,
            station_location: None,
            station_bandwidth: None,
            station_mime: None,
            relia: None,
            bookmark: None,
            display: Some(message),
        }
    }
}