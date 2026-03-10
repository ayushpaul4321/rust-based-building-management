use gloo_net::http::Request;
use shared_types::{Building, NewBuilding};

const API_BASE_URL: &str = "http://localhost:3000/api";

/// Fetch buildings from the API, optionally filtered by type
pub async fn fetch_buildings(type_filter: Option<&str>) -> Result<Vec<Building>, String> {
    let url = match type_filter {
        Some(building_type) => format!("{}/buildings?type={}", API_BASE_URL, building_type),
        None => format!("{}/buildings", API_BASE_URL),
    };

    let response = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.ok() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("HTTP {}: {}", status, error_text));
    }

    response
        .json::<Vec<Building>>()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))
}

/// Create a new building via the API
pub async fn create_building(building: NewBuilding) -> Result<Building, String> {
    let url = format!("{}/buildings", API_BASE_URL);

    let response = Request::post(&url)
        .json(&building)
        .map_err(|e| format!("Failed to serialize building: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.ok() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("HTTP {}: {}", status, error_text));
    }

    response
        .json::<Building>()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))
}

/// Fetch a specific building by ID
pub async fn fetch_building_by_id(id: i32) -> Result<Building, String> {
    let url = format!("{}/buildings/{}", API_BASE_URL, id);

    let response = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.ok() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("HTTP {}: {}", status, error_text));
    }

    response
        .json::<Building>()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))
}
