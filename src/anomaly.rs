use crate::{AnomalyType, AuthzEvent, Cluster, Decision};
use std::collections::HashSet;

pub fn detect_anomalies(_cluster: &Cluster, events: &[AuthzEvent]) -> Vec<AnomalyType> {
    let mut anomalies = Vec::new();

    if check_high_density_burst(events) {
        anomalies.push(AnomalyType::HighDensityBurst);
    }

    if check_unusual_deny_rate(events) {
        anomalies.push(AnomalyType::UnusualDenyRate);
    }

    if check_geographic_spread(events) {
        anomalies.push(AnomalyType::GeographicSpread);
    }

    if check_response_time_spike(events) {
        anomalies.push(AnomalyType::ResponseTimeSpike);
    }

    anomalies
}

fn check_high_density_burst(events: &[AuthzEvent]) -> bool {
    if events.len() < 100 {
        return false;
    }

    let mut sorted_events: Vec<_> = events.iter().collect();
    sorted_events.sort_by_key(|e| e.timestamp);

    for i in 0..sorted_events.len().saturating_sub(99) {
        let start_time = sorted_events[i].timestamp;
        let end_time = sorted_events[i + 99].timestamp;
        
        if end_time - start_time < 1000 {
            return true;
        }
    }

    false
}

fn check_unusual_deny_rate(events: &[AuthzEvent]) -> bool {
    if events.is_empty() {
        return false;
    }

    let deny_count = events.iter().filter(|e| e.decision == Decision::Deny).count();
    let deny_rate = deny_count as f64 / events.len() as f64;

    let baseline_deny_rate = 0.15;
    let std_dev = 0.05;

    let z_score = (deny_rate - baseline_deny_rate).abs() / std_dev;
    z_score > 2.0
}

fn check_geographic_spread(events: &[AuthzEvent]) -> bool {
    if events.len() < 10 {
        return false;
    }

    let mut sorted_events: Vec<_> = events.iter().collect();
    sorted_events.sort_by_key(|e| e.timestamp);

    for i in 0..sorted_events.len() {
        let window_start = sorted_events[i].timestamp;
        let window_end = window_start + 60_000;

        let mut unique_locations = HashSet::new();
        
        for j in i..sorted_events.len() {
            if sorted_events[j].timestamp > window_end {
                break;
            }
            
            let lat_rounded = (sorted_events[j].latitude * 1000.0).round() as i64;
            let lon_rounded = (sorted_events[j].longitude * 1000.0).round() as i64;
            unique_locations.insert((lat_rounded, lon_rounded));
            
            if unique_locations.len() > 10 {
                return true;
            }
        }
    }

    false
}

fn check_response_time_spike(events: &[AuthzEvent]) -> bool {
    if events.is_empty() {
        return false;
    }

    let sum: u64 = events.iter().map(|e| e.response_time_ms as u64).sum();
    let avg = sum as f64 / events.len() as f64;

    let variance: f64 = events
        .iter()
        .map(|e| {
            let diff = e.response_time_ms as f64 - avg;
            diff * diff
        })
        .sum::<f64>()
        / events.len() as f64;
    
    let std_dev = variance.sqrt();

    let baseline_response_time = 50.0;
    let baseline_std_dev = 20.0;

    let z_score = (avg - baseline_response_time).abs() / baseline_std_dev;
    z_score > 3.0 || std_dev > baseline_std_dev * 2.0
}

pub fn compute_risk_score(cluster: &Cluster, anomalies: &[AnomalyType]) -> f64 {
    if anomalies.is_empty() {
        return 0.0;
    }

    let mut base_score = 0.0;
    let mut multiplier = 1.0;

    for anomaly in anomalies {
        match anomaly {
            AnomalyType::HighDensityBurst => base_score += 0.4,
            AnomalyType::UnusualDenyRate => base_score += 0.3,
            AnomalyType::GeographicSpread => base_score += 0.25,
            AnomalyType::ResponseTimeSpike => base_score += 0.15,
        }
    }

    if cluster.event_count > 1000 {
        multiplier = 1.2;
    } else if cluster.event_count > 500 {
        multiplier = 1.1;
    }

    f64::min(base_score * multiplier, 1.0)
}
