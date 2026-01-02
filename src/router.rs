use axum::{
    Router,
    routing::get,
};
use tower_http::trace::TraceLayer;

use crate::handlers::{
    icon_handler, login_handler, radiobrowser_handler, root_handler, stat_handler,
    stations_handler,
};
use crate::models::StationData;

#[derive(Clone)]
pub struct AppState {
    pub stations: StationData,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Icon endpoint
        .route("/ycast/icon", get(icon_handler))
        .route("/icon", get(icon_handler))
        
        // Yamaha-specific endpoints
        .route(
            "/setupapp/Yamaha/asp/BrowseXML/statxml.asp",
            get(stat_handler),
        )
        .route(
            "/setupapp/Yamaha/asp/BrowseXML/loginXML.asp",
            get(login_handler),
        )
        
        // Station browsing endpoints
        .route("/ycast/my_stations/", get(stations_handler))
        .route("/ycast/my_stations/:directory", get(stations_handler))
        
        // Radiobrowser endpoint
        .route("/ycast/radiobrowser/", get(radiobrowser_handler))
        
        // Root endpoints
        .route("/ycast", get(root_handler))
        .route("/", get(root_handler))
        
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}