use wasm_bindgen::prelude::*;
use crate::{AuthzEvent, Cluster, clustering, anomaly, ingest_events};
use serde::{Serialize, Deserialize};

#[wasm_bindgen]
pub struct AuthzAnalyzer {
    events: Vec<AuthzEvent>,
}

#[derive(Serialize, Deserialize)]
pub struct AnalysisParams {
    pub epsilon_km: f64,
    pub min_cluster_size: usize,
    #[serde(default)]
    pub time_window_ms: Option<u64>,
}

#[derive(Serialize, Deserialize)]
pub struct AnalysisResult {
    pub clusters: Vec<Cluster>,
    pub total_events: usize,
    pub processing_time_ms: f64,
    pub anomaly_summary: AnomalySummary,
}

#[derive(Serialize, Deserialize)]
pub struct AnomalySummary {
    pub high_risk: usize,
    pub medium_risk: usize,
    pub low_risk: usize,
}

#[wasm_bindgen]
impl AuthzAnalyzer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
        }
    }

    #[wasm_bindgen]
    pub fn load_events(&mut self, json_string: &str) -> Result<(), JsValue> {
        self.events = ingest_events(json_string)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse events: {}", e)))?;
        Ok(())
    }

    #[wasm_bindgen]
    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    #[wasm_bindgen]
    pub fn analyze(&self, params_json: &str) -> Result<String, JsValue> {
        let start_time = now();

        let params: AnalysisParams = serde_json::from_str(params_json)
            .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

        let events_to_process = if let Some(time_window) = params.time_window_ms {
            let current_time = self.events.iter().map(|e| e.timestamp).max().unwrap_or(0);
            let cutoff_time = current_time.saturating_sub(time_window);
            self.events
                .iter()
                .filter(|e| e.timestamp >= cutoff_time)
                .cloned()
                .collect::<Vec<_>>()
        } else {
            self.events.clone()
        };

        let mut clusters = clustering::cluster_events(
            &events_to_process,
            params.epsilon_km,
            params.min_cluster_size,
        );

        for cluster in &mut clusters {
            let cluster_events = clustering::get_cluster_events(
                &events_to_process,
                cluster,
                params.epsilon_km,
            );
            
            // Convert Vec<&AuthzEvent> to Vec<AuthzEvent> for anomaly detection
            let owned_events: Vec<AuthzEvent> = cluster_events.iter().map(|&e| e.clone()).collect();
            
            let anomalies = anomaly::detect_anomalies(cluster, &owned_events);
            let risk_score = anomaly::compute_risk_score(cluster, &anomalies);
            
            cluster.anomaly_flags = anomalies;
            cluster.risk_score = risk_score;
        }

        let processing_time = now() - start_time;

        let anomaly_summary = calculate_anomaly_summary(&clusters);

        let result = AnalysisResult {
            clusters,
            total_events: events_to_process.len(),
            processing_time_ms: processing_time,
            anomaly_summary,
        };

        serde_json::to_string(&result)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize result: {}", e)))
    }

    #[wasm_bindgen]
    pub fn get_events_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.events)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize events: {}", e)))
    }
}

fn calculate_anomaly_summary(clusters: &[Cluster]) -> AnomalySummary {
    let mut high_risk = 0;
    let mut medium_risk = 0;
    let mut low_risk = 0;

    for cluster in clusters {
        if cluster.risk_score >= 0.7 {
            high_risk += 1;
        } else if cluster.risk_score >= 0.3 {
            medium_risk += 1;
        } else if cluster.risk_score > 0.0 {
            low_risk += 1;
        }
    }

    AnomalySummary {
        high_risk,
        medium_risk,
        low_risk,
    }
}

fn now() -> f64 {
    js_sys::Date::now()
}
