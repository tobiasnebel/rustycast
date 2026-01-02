use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

use crate::models::{Item, ListOfItems};
use crate::router::AppState;

#[derive(Deserialize)]
pub struct QueryParams {
    vtuner: Option<bool>,
    mac: Option<String>,
    id: Option<String>,
    token: Option<String>,
}

/// Root handler - serves the main menu
pub async fn root_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    info!("RootHandler");
    
    let base_url = get_base_url(&headers);
    let dir_count = state.stations.directories.len() as i32;
    
    let items = vec![
        Item::directory(
            "My Stations".to_string(),
            format!("{}/my_stations/?vtuner=true", base_url),
            dir_count,
        ),
        Item::directory(
            "### Gruss vom Tobse :-) ###".to_string(),
            format!("{}/radiobrowser/?vtuner=true", base_url),
            1,
        ),
    ];
    
    let response = ListOfItems {
        item_count: -1, // needs to be -1 for root
        items,
    };
    
    xml_response(response, true)
}

/// Stations handler - lists directories or stations within a directory
pub async fn stations_handler(
    State(state): State<AppState>,
    Path(directory): Path<Option<String>>,
    Query(params): Query<QueryParams>,
    headers: HeaderMap,
) -> Response {
    info!("StationsHandler");
    
    if let Some(mac) = params.mac {
        info!("Request from MAC: {}", mac);
    }
    
    let base_url = get_base_url(&headers);
    
    match directory {
        None => {
            // List all directories
            info!("Responding with directories");
            
            let items: Vec<Item> = state
                .stations
                .directories
                .iter()
                .map(|dir| {
                    let url = format!("{}/my_stations/{}?vtuner=true", base_url, dir.name);
                    Item::directory(
                        dir.name.clone(),
                        url,
                        dir.stations.len() as i32,
                    )
                })
                .collect();
            
            let response = ListOfItems {
                item_count: items.len() as i32,
                items,
            };
            
            xml_response(response, true)
        }
        Some(dir_name) => {
            // List stations in directory
            info!("Responding with stations for directory: {}", dir_name);
            
            if let Some(directory) = state.stations.directories.iter().find(|d| d.name == dir_name) {
                let items: Vec<Item> = directory
                    .stations
                    .iter()
                    .filter_map(|station| {
                        // Find the station ID
                        state.stations.stations_by_id
                            .iter()
                            .find(|(_, s)| s.name == station.station_name && s.directory == dir_name)
                            .map(|(id, s)| {
                                Item::station(
                                    id.clone(),
                                    s.name.clone(),
                                    s.url.clone(),
                                    s.directory.clone(),
                                    base_url.clone(),
                                )
                            })
                    })
                    .collect();
                
                let response = ListOfItems {
                    item_count: items.len() as i32,
                    items,
                };
                
                xml_response(response, true)
            } else {
                let response = ListOfItems {
                    item_count: 1,
                    items: vec![Item::display("Directory not found".to_string())],
                };
                xml_response(response, true)
            }
        }
    }
}

/// Login handler - handles Yamaha login requests
pub async fn login_handler(Query(params): Query<QueryParams>) -> Response {
    info!("LoginHandler");
    
    if params.token == Some("0".to_string()) {
        info!("Sending EncryptedToken");
        // ATTENTION: RX-V receiver will REJECT the response if it contains 
        // '<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>' preamble in response!
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/xml")],
            "<EncryptedToken>0000000000000000</EncryptedToken>",
        )
            .into_response()
    } else {
        info!("Redirecting to root");
        // For other login requests, we would normally redirect to root
        // But since we can't easily call root_handler here, we'll return a simple response
        let response = ListOfItems {
            item_count: 0,
            items: vec![],
        };
        xml_response(response, true)
    }
}

/// Stat handler - returns a single station by ID
pub async fn stat_handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
    headers: HeaderMap,
) -> Response {
    info!("StatHandler");
    
    if let Some(station_id) = params.id {
        info!("Request for station ID: {}", station_id);
        
        let base_url = get_base_url(&headers);
        
        if let Some(station) = state.stations.stations_by_id.get(&station_id) {
            info!("Responding with station: {}", station.name);
            
            let item = Item::station(
                station.id.clone(),
                station.name.clone(),
                station.url.clone(),
                station.directory.clone(),
                base_url,
            );
            
            let response = ListOfItems {
                item_count: 1,
                items: vec![item],
            };
            
            xml_response(response, true)
        } else {
            warn!("Station '{}' not found", station_id);
            let response = ListOfItems {
                item_count: 1,
                items: vec![Item::display("Station not found :-(".to_string())],
            };
            xml_response(response, true)
        }
    } else {
        let response = ListOfItems {
            item_count: 1,
            items: vec![Item::display("Missing station ID".to_string())],
        };
        xml_response(response, true)
    }
}

/// Radiobrowser handler - dummy implementation
pub async fn radiobrowser_handler(headers: HeaderMap) -> Response {
    info!("RadiobrowserHandler");
    
    let base_url = get_base_url(&headers);
    let now = chrono::Utc::now();
    
    let items = vec![Item::directory(
        format!("{}.{}", now.format("%H:%M:%S"), now.timestamp_subsec_nanos()),
        format!("{}/radiobrowser/dummy", base_url),
        1,
    )];
    
    let response = ListOfItems {
        item_count: 1,
        items,
    };
    
    xml_response(response, true)
}

/// Icon handler - serves a placeholder icon
pub async fn icon_handler() -> Response {
    info!("IconHandler");
    
    // Serve a simple 1x1 transparent PNG as placeholder
    let png_data = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
        0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
        0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
        0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41,
        0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
        0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
        0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
        0x42, 0x60, 0x82,
    ];
    
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/png")],
        png_data,
    )
        .into_response()
}

// Helper functions

fn get_base_url(headers: &HeaderMap) -> String {
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    
    format!("http://{}/ycast", host)
}

fn xml_response(data: ListOfItems, include_preamble: bool) -> Response {
    let mut xml = String::new();
    
    if include_preamble {
        xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\" ?>\n");
    }
    
    match quick_xml::se::to_string(&data) {
        Ok(serialized) => {
            xml.push_str(&serialized);
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
                xml,
            )
                .into_response()
        }
        Err(e) => {
            warn!("Failed to serialize XML: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to generate XML response",
            )
                .into_response()
        }
    }
}