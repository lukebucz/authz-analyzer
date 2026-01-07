import json
import random
from datetime import datetime

def generate_test_data(n_events=100000, n_clusters=50):
    """
    Generate test authorization events for the analyzer.
    
    Args:
        n_events: Number of events to generate
        n_clusters: Number of geographic clusters
    
    Returns:
        List of event dictionaries
    """
    events = []
    base_time = int(datetime.now().timestamp() * 1000)
    
    # Generate cluster centers (major cities + random)
    cluster_centers = [
        (38.9072, -77.0369),  # Washington DC
        (39.2904, -76.6122),  # Baltimore
        (37.5407, -77.4360),  # Richmond
        (36.8529, -75.9780),  # Virginia Beach
        (39.9526, -75.1652),  # Philadelphia
        (40.7128, -74.0060),  # New York City
        (42.3601, -71.0589),  # Boston
        (33.7490, -84.3880),  # Atlanta
    ]
    
    # Add random cluster centers
    for _ in range(n_clusters - len(cluster_centers)):
        cluster_centers.append((
            random.uniform(36.0, 40.0),
            random.uniform(-79.0, -75.0)
        ))
    
    users = [f"user_{i:04d}" for i in range(500)]
    resources = [f"/api/v1/resource/{i}" for i in range(100)]
    
    # Track which clusters should have anomalies
    anomalous_clusters = random.sample(range(len(cluster_centers)), k=min(5, len(cluster_centers)))
    
    for i in range(n_events):
        center_idx = random.choice(range(len(cluster_centers)))
        center = cluster_centers[center_idx]
        
        # Add some anomalous bursts (1% chance, concentrated in specific clusters)
        if center_idx in anomalous_clusters and random.random() < 0.02:
            time_offset = random.randint(0, 100)  # Very tight time window
        else:
            time_offset = random.randint(0, 86400000)  # 24 hours
        
        # Add geographic spread for anomalous clusters
        if center_idx in anomalous_clusters and random.random() < 0.1:
            # Wider geographic spread
            lat_noise = random.gauss(0, 0.05)
            lon_noise = random.gauss(0, 0.05)
        else:
            lat_noise = random.gauss(0, 0.01)
            lon_noise = random.gauss(0, 0.01)
        
        # Higher deny rate for some anomalous clusters
        deny_rate = 0.35 if center_idx in anomalous_clusters[:2] and random.random() < 0.5 else 0.15
        
        # Response time spikes for anomalous clusters
        if center_idx in anomalous_clusters[2:4] and random.random() < 0.3:
            response_time = int(abs(random.gauss(150, 30)))  # Spike
        else:
            response_time = int(abs(random.gauss(50, 20)))
        
        events.append({
            "id": i,
            "timestamp": base_time - time_offset,
            "latitude": center[0] + lat_noise,
            "longitude": center[1] + lon_noise,
            "user_id": random.choice(users),
            "resource": random.choice(resources),
            "decision": "Allow" if random.random() > deny_rate else "Deny",
            "response_time_ms": response_time
        })
    
    return events

def main():
    # Generate different sized datasets
    sizes = [
        (1000, "small"),
        (10000, "medium"),
        (100000, "large"),
    ]
    
    for size, label in sizes:
        print(f"Generating {label} dataset ({size} events)...")
        events = generate_test_data(n_events=size, n_clusters=max(5, size // 2000))
        
        filename = f"test_events_{label}.json"
        with open(filename, "w") as f:
            json.dump(events, f)
        
        print(f"✓ Saved {len(events)} events to {filename}")
        
        # Calculate some stats
        deny_count = sum(1 for e in events if e["decision"] == "Deny")
        print(f"  - Deny rate: {deny_count / len(events) * 100:.1f}%")
        print(f"  - Time span: {(max(e['timestamp'] for e in events) - min(e['timestamp'] for e in events)) / 3600000:.1f} hours")
        print()

if __name__ == "__main__":
    main()
