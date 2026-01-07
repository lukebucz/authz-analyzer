use crate::{AuthzEvent, Cluster, haversine_distance};
use std::collections::VecDeque;

pub fn cluster_events(events: &[AuthzEvent], epsilon: f64, min_points: usize) -> Vec<Cluster> {
    if events.is_empty() {
        return Vec::new();
    }

    let n = events.len();
    let mut labels = vec![-1i32; n];
    let mut cluster_id = 0i32;

    for i in 0..n {
        if labels[i] != -1 {
            continue;
        }

        let neighbors = find_neighbors(events, i, epsilon);
        
        if neighbors.len() < min_points {
            labels[i] = -2;
            continue;
        }

        labels[i] = cluster_id;
        
        let mut seed_set: VecDeque<usize> = neighbors.into_iter().collect();
        
        while let Some(q) = seed_set.pop_front() {
            if labels[q] == -2 {
                labels[q] = cluster_id;
            }
            
            if labels[q] != -1 {
                continue;
            }
            
            labels[q] = cluster_id;
            
            let q_neighbors = find_neighbors(events, q, epsilon);
            
            if q_neighbors.len() >= min_points {
                for &neighbor in &q_neighbors {
                    if labels[neighbor] == -1 || labels[neighbor] == -2 {
                        seed_set.push_back(neighbor);
                    }
                }
            }
        }
        
        cluster_id += 1;
    }

    build_clusters(events, &labels, cluster_id)
}

fn find_neighbors(events: &[AuthzEvent], idx: usize, epsilon: f64) -> Vec<usize> {
    let point = &events[idx];
    let mut neighbors = Vec::new();
    
    for (i, event) in events.iter().enumerate() {
        let distance = haversine_distance(
            point.latitude,
            point.longitude,
            event.latitude,
            event.longitude,
        );
        
        if distance <= epsilon {
            neighbors.push(i);
        }
    }
    
    neighbors
}

fn build_clusters(events: &[AuthzEvent], labels: &[i32], num_clusters: i32) -> Vec<Cluster> {
    let mut clusters = Vec::new();
    
    for cluster_id in 0..num_clusters {
        let cluster_events: Vec<&AuthzEvent> = events
            .iter()
            .zip(labels.iter())
            .filter(|(_, &label)| label == cluster_id)
            .map(|(event, _)| event)
            .collect();
        
        if cluster_events.is_empty() {
            continue;
        }

        let centroid = calculate_centroid(&cluster_events);
        
        clusters.push(Cluster {
            id: cluster_id as u32,
            centroid,
            event_count: cluster_events.len(),
            risk_score: 0.0,
            anomaly_flags: Vec::new(),
        });
    }
    
    clusters
}

fn calculate_centroid(events: &[&AuthzEvent]) -> (f64, f64) {
    let sum_lat: f64 = events.iter().map(|e| e.latitude).sum();
    let sum_lon: f64 = events.iter().map(|e| e.longitude).sum();
    let count = events.len() as f64;
    
    (sum_lat / count, sum_lon / count)
}

pub fn get_cluster_events<'a>(
    events: &'a [AuthzEvent],
    cluster: &Cluster,
    epsilon: f64,
) -> Vec<&'a AuthzEvent> {
    events
        .iter()
        .filter(|event| {
            let distance = haversine_distance(
                event.latitude,
                event.longitude,
                cluster.centroid.0,
                cluster.centroid.1,
            );
            distance <= epsilon
        })
        .collect()
}
