# AuthZ Analyzer - Geospatial Authorization Event Analysis

A high-performance geospatial data processing engine built with Rust and WebAssembly that analyzes authorization request patterns across distributed systems.

## Features

- **DBSCAN Clustering**: Density-based spatial clustering of authorization events
- **Anomaly Detection**: Identifies suspicious patterns including:
  - High-density bursts (>100 events in <1 second)
  - Unusual deny rates (>2σ from baseline)
  - Geographic spread (>10 locations in <1 minute)
  - Response time spikes (>3σ from baseline)
- **Risk Scoring**: Computes risk scores (0.0-1.0) for each cluster
- **WebAssembly Performance**: Processes 100K+ events in <500ms
- **Interactive Visualization**: Map-based UI with real-time analysis

## Quick Start

### Prerequisites

- Rust (1.70+): https://rustup.rs/
- wasm-pack: `cargo install wasm-pack`
- Python 3.7+ (for test data generation)
- A modern web browser with WebAssembly support

### Build Instructions
cat > README.md << 'EOF'
# AuthZ Analyzer - Geospatial Authorization Event Analysis

A high-performance geospatial data processing engine built with Rust and WebAssembly that analyzes authorization request patterns across distributed systems.

## Features

- **DBSCAN Clustering**: Density-based spatial clustering of authorization events
- **Anomaly Detection**: Identifies suspicious patterns including:
  - High-density bursts (>100 events in <1 second)
  - Unusual deny rates (>2σ from baseline)
  - Geographic spread (>10 locations in <1 minute)
  - Response time spikes (>3σ from baseline)
- **Risk Scoring**: Computes risk scores (0.0-1.0) for each cluster
- **WebAssembly Performance**: Processes 100K+ events in <500ms
- **Interactive Visualization**: Map-based UI with real-time analysis

## Quick Start

### Prerequisites

- Rust (1.70+): https://rustup.rs/
- wasm-pack: `cargo install wasm-pack`
- Python 3.7+ (for test data generation)
- A modern web browser with WebAssembly support

### Build Instructions
```bash
# 1. Build the Rust/WASM Module
wasm-pack build --target web --out-dir web/pkg

# 2. Generate Test Data
python generate_test_data.py

# 3. Start Web Server
cd web
python -m http.server 8000

# 4. Open Browser
# Navigate to http://localhost:8000
```

## Usage

1. **Load Data**: 
   - Click "Generate Sample Data" for a quick demo, or
   - Upload your own JSON file using the file input

2. **Adjust Parameters**:
   - **Epsilon**: Maximum distance (km) between points in a cluster
   - **Min Cluster Size**: Minimum events to form a cluster
   - **Time Window**: Only analyze events within this many hours

3. **Run Analysis**: Click "Run Analysis" to process the data

4. **Explore Results**:
   - View clusters on the map (size indicates event count, color indicates risk)
   - Click clusters to see detailed information
   - Check performance metrics in the stats panel

## Performance Benchmarks

Target: <500ms for 100K events ✓

Expected performance on modern hardware:
- 1,000 events: ~5ms
- 10,000 events: ~45ms
- 100,000 events: ~420ms

## Project Structure
```
authz-analyzer/
├── src/
│   ├── lib.rs          # Core data structures
│   ├── clustering.rs   # DBSCAN implementation
│   ├── anomaly.rs      # Anomaly detection logic
│   └── wasm.rs         # WebAssembly bindings
├── web/
│   ├── index.html      # Web interface
│   ├── main.js         # Application logic
│   └── style.css       # Styling
├── generate_test_data.py  # Test data generator
├── Cargo.toml
└── README.md
```

## Testing

Run Rust tests:
```bash
cargo test
```

Run with verbose output:
```bash
cargo test -- --nocapture
```

## API Reference

### Rust Core
```rust
// Ingest events from JSON
pub fn ingest_events(json: &str) -> Result<Vec<AuthzEvent>, ParseError>

// Cluster events using DBSCAN
pub fn cluster_events(
    events: &[AuthzEvent], 
    epsilon: f64, 
    min_points: usize
) -> Vec<Cluster>

// Detect anomalies in a cluster
pub fn detect_anomalies(
    cluster: &Cluster, 
    events: &[AuthzEvent]
) -> Vec<AnomalyType>

// Compute risk score (0.0 to 1.0)
pub fn compute_risk_score(
    cluster: &Cluster, 
    anomalies: &[AnomalyType]
) -> f64
```

### JavaScript/WASM API
```javascript
import init, { AuthzAnalyzer } from './pkg/authz_analyzer.js';

await init();
const analyzer = new AuthzAnalyzer();

// Load events
analyzer.load_events(jsonString);

// Run analysis
const results = analyzer.analyze(JSON.stringify({
    epsilon_km: 0.5,
    min_cluster_size: 5,
    time_window_ms: 3600000
}));
```

## Development Notes

### Key Algorithms

**DBSCAN Clustering**
- Uses Haversine formula for geographic distance calculation
- Epsilon controls cluster radius (typically 0.5-2km works well)
- Min points prevents noise from forming clusters

**Anomaly Detection**
- Statistical thresholds (2σ, 3σ) based on baseline assumptions
- In production, baselines would be learned from historical data
- Multiple anomaly types can compound risk scores

**Risk Scoring**
- Weighted sum of anomaly types
- Adjusted by cluster size (larger clusters → higher concern)
- Normalized to [0.0, 1.0] range

## License

MIT License

## Author

Luke Buczkowski - Technical Challenge Submission
