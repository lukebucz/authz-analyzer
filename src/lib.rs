use serde::{Deserialize, Serialize};

pub mod clustering;
pub mod anomaly;
pub mod wasm;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthzEvent {
    pub id: u64,
    pub timestamp: u64,
    pub latitude: f64,
    pub longitude: f64,
    pub user_id: String,
    pub resource: String,
    pub decision: Decision,
    pub response_time_ms: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Decision {
    Allow,
    Deny,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cluster {
    pub id: u32,
    pub centroid: (f64, f64),
    pub event_count: usize,
    pub risk_score: f64,
    pub anomaly_flags: Vec<AnomalyType>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AnomalyType {
    HighDensityBurst,
    UnusualDenyRate,
    GeographicSpread,
    ResponseTimeSpike,
}

#[derive(Debug)]
pub enum ParseError {
    JsonError(String),
    InvalidData(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::JsonError(e) => write!(f, "JSON parsing error: {}", e),
            ParseError::InvalidData(e) => write!(f, "Invalid data: {}", e),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn ingest_events(json: &str) -> Result<Vec<AuthzEvent>, ParseError> {
    serde_json::from_str(json)
        .map_err(|e| ParseError::JsonError(e.to_string()))
}

pub fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_KM: f64 = 6371.0;
    
    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();
    let delta_lat = (lat2 - lat1).to_radians();
    let delta_lon = (lon2 - lon1).to_radians();
    
    let a = (delta_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (delta_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    
    EARTH_RADIUS_KM * c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haversine_distance() {
        let dc = (38.9072, -77.0369);
        let baltimore = (39.2904, -76.6122);
        let distance = haversine_distance(dc.0, dc.1, baltimore.0, baltimore.1);
        assert!((distance - 57.0).abs() < 5.0);
    }

    #[test]
    fn test_ingest_events() {
        let json = r#"[{"id": 1, "timestamp": 1609459200000, "latitude": 38.9072, "longitude": -77.0369, "user_id": "user_001", "resource": "/api/v1/resource/1", "decision": "Allow", "response_time_ms": 45}]"#;
        let events = ingest_events(json).unwrap();
        assert_eq!(events.len(), 1);
    }
}
