import init, { AuthzAnalyzer } from './pkg/authz_analyzer.js';

let analyzer;
let map;
let markerLayer;
let currentClusters = [];

async function initApp() {
    try {
        await init();
        analyzer = new AuthzAnalyzer();
        console.log('WASM module loaded successfully');
        
        initMap();
        setupEventListeners();
    } catch (error) {
        console.error('Failed to initialize WASM module:', error);
        alert('Failed to load the analysis engine. Please refresh the page.');
    }
}

function initMap() {
    map = L.map('map').setView([38.9072, -77.0369], 8);
    
    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '© OpenStreetMap contributors',
        maxZoom: 18
    }).addTo(map);
    
    markerLayer = L.layerGroup().addTo(map);
}

function setupEventListeners() {
    document.getElementById('fileInput').addEventListener('change', handleFileUpload);
    document.getElementById('generateBtn').addEventListener('click', generateSampleData);
    document.getElementById('analyzeBtn').addEventListener('click', runAnalysis);
    document.getElementById('closeInfo').addEventListener('click', () => {
        document.getElementById('clusterInfo').classList.add('hidden');
    });
    
    document.getElementById('epsilon').addEventListener('input', (e) => {
        document.getElementById('epsilonValue').textContent = e.target.value;
    });
    
    document.getElementById('minPoints').addEventListener('input', (e) => {
        document.getElementById('minPointsValue').textContent = e.target.value;
    });
    
    document.getElementById('timeWindow').addEventListener('input', (e) => {
        document.getElementById('timeWindowValue').textContent = e.target.value;
    });
}

async function handleFileUpload(event) {
    const file = event.target.files[0];
    if (!file) return;
    
    try {
        const text = await file.text();
        analyzer.load_events(text);
        
        const count = analyzer.event_count();
        document.getElementById('totalEvents').textContent = count.toLocaleString();
        document.getElementById('analyzeBtn').disabled = false;
        
        console.log(`Loaded ${count} events`);
    } catch (error) {
        console.error('Error loading file:', error);
        alert('Failed to load events: ' + error);
    }
}

function generateSampleData() {
    const events = generateTestData(10000, 15);
    const jsonString = JSON.stringify(events);
    
    try {
        analyzer.load_events(jsonString);
        const count = analyzer.event_count();
        document.getElementById('totalEvents').textContent = count.toLocaleString();
        document.getElementById('analyzeBtn').disabled = false;
        
        console.log(`Generated and loaded ${count} events`);
    } catch (error) {
        console.error('Error loading generated data:', error);
        alert('Failed to load generated data: ' + error);
    }
}

function generateTestData(nEvents = 10000, nClusters = 15) {
    const events = [];
    const baseTime = Date.now();
    
    const clusterCenters = [
        [38.9072, -77.0369],
        [39.2904, -76.6122],
        [37.5407, -77.4360],
        [36.8529, -75.9780],
        [39.9526, -75.1652],
    ];
    
    for (let i = clusterCenters.length; i < nClusters; i++) {
        clusterCenters.push([
            36.0 + Math.random() * 4.0,
            -79.0 + Math.random() * 4.0
        ]);
    }
    
    const users = Array.from({ length: 500 }, (_, i) => `user_${String(i).padStart(4, '0')}`);
    const resources = Array.from({ length: 100 }, (_, i) => `/api/v1/resource/${i}`);
    
    for (let i = 0; i < nEvents; i++) {
        const center = clusterCenters[Math.floor(Math.random() * clusterCenters.length)];
        
        let timeOffset;
        if (Math.random() < 0.01) {
            timeOffset = Math.floor(Math.random() * 100);
        } else {
            timeOffset = Math.floor(Math.random() * 86400000);
        }
        
        const lat = center[0] + (Math.random() - 0.5) * 0.02;
        const lon = center[1] + (Math.random() - 0.5) * 0.02;
        
        events.push({
            id: i,
            timestamp: baseTime - timeOffset,
            latitude: lat,
            longitude: lon,
            user_id: users[Math.floor(Math.random() * users.length)],
            resource: resources[Math.floor(Math.random() * resources.length)],
            decision: Math.random() > 0.15 ? 'Allow' : 'Deny',
            response_time_ms: Math.max(0, Math.floor(50 + (Math.random() - 0.5) * 40))
        });
    }
    
    return events;
}

async function runAnalysis() {
    const epsilon = parseFloat(document.getElementById('epsilon').value);
    const minPoints = parseInt(document.getElementById('minPoints').value);
    const timeWindow = parseInt(document.getElementById('timeWindow').value);
    
    const params = {
        epsilon_km: epsilon,
        min_cluster_size: minPoints,
        time_window_ms: timeWindow * 3600000
    };
    
    try {
        const startTime = performance.now();
        const resultJson = analyzer.analyze(JSON.stringify(params));
        const result = JSON.parse(resultJson);
        const endTime = performance.now();
        
        console.log('Analysis complete:', result);
        
        document.getElementById('totalEvents').textContent = result.total_events.toLocaleString();
        document.getElementById('clustersFound').textContent = result.clusters.length;
        document.getElementById('processingTime').textContent = result.processing_time_ms.toFixed(2) + ' ms';
        document.getElementById('highRisk').textContent = result.anomaly_summary.high_risk;
        document.getElementById('mediumRisk').textContent = result.anomaly_summary.medium_risk;
        document.getElementById('lowRisk').textContent = result.anomaly_summary.low_risk;
        
        const throughput = (result.total_events / (result.processing_time_ms / 1000)).toFixed(0);
        console.log(`Throughput: ${throughput} events/second`);
        
        currentClusters = result.clusters;
        visualizeClusters(result.clusters);
        
    } catch (error) {
        console.error('Analysis error:', error);
        alert('Analysis failed: ' + error);
    }
}

function visualizeClusters(clusters) {
    markerLayer.clearLayers();
    
    if (clusters.length === 0) {
        alert('No clusters found with current parameters. Try adjusting epsilon or min cluster size.');
        return;
    }
    
    clusters.forEach(cluster => {
        const color = getRiskColor(cluster.risk_score);
        const size = Math.min(20 + cluster.event_count / 10, 40);
        const icon = L.divIcon({
            className: 'custom-marker',
            html: `<div style="background-color: ${color}; width: ${size}px; height: ${size}px; border-radius: 50%; border: 3px solid white; box-shadow: 0 2px 8px rgba(0,0,0,0.3);"></div>`,
            iconSize: [size, size],
            iconAnchor: [size/2, size/2]
        });
        
        const marker = L.marker([cluster.centroid[0], cluster.centroid[1]], { icon })
            .addTo(markerLayer)
            .on('click', () => showClusterInfo(cluster));
    });
    
    if (clusters.length > 0) {
        const bounds = L.latLngBounds(clusters.map(c => [c.centroid[0], c.centroid[1]]));
        map.fitBounds(bounds, { padding: [50, 50] });
    }
}

function getRiskColor(riskScore) {
    if (riskScore >= 0.7) return '#ff6b6b';
    if (riskScore >= 0.3) return '#ffa726';
    if (riskScore > 0.0) return '#66bb6a';
    return '#adb5bd';
}

function getRiskLevel(riskScore) {
    if (riskScore >= 0.7) return { text: 'HIGH', class: 'risk-high' };
    if (riskScore >= 0.3) return { text: 'MEDIUM', class: 'risk-medium' };
    if (riskScore > 0.0) return { text: 'LOW', class: 'risk-low' };
    return { text: 'NONE', class: '' };
}

function formatAnomalyType(anomaly) {
    const map = {
        'HighDensityBurst': 'High Density Burst',
        'UnusualDenyRate': 'Unusual Deny Rate',
        'GeographicSpread': 'Geographic Spread',
        'ResponseTimeSpike': 'Response Time Spike'
    };
    return map[anomaly] || anomaly;
}

function showClusterInfo(cluster) {
    const infoPanel = document.getElementById('clusterInfo');
    const detailsDiv = document.getElementById('clusterDetails');
    
    const risk = getRiskLevel(cluster.risk_score);
    
    const anomalyList = cluster.anomaly_flags.length > 0
        ? `<ul class="anomaly-list">${cluster.anomaly_flags.map(a => `<li>${formatAnomalyType(a)}</li>`).join('')}</ul>`
        : '<p style="color: #6c757d; font-style: italic;">No anomalies detected</p>';
    
    detailsDiv.innerHTML = `
        <div class="detail-row">
            <div class="detail-label">Cluster ID</div>
            <div class="detail-value">#${cluster.id}</div>
        </div>
        <div class="detail-row">
            <div class="detail-label">Event Count</div>
            <div class="detail-value">${cluster.event_count.toLocaleString()}</div>
        </div>
        <div class="detail-row">
            <div class="detail-label">Location</div>
            <div class="detail-value">${cluster.centroid[0].toFixed(4)}, ${cluster.centroid[1].toFixed(4)}</div>
        </div>
        <div class="detail-row">
            <div class="detail-label">Risk Score</div>
            <div class="detail-value">
                ${(cluster.risk_score * 100).toFixed(1)}% 
                <span class="risk-badge ${risk.class}">${risk.text}</span>
            </div>
        </div>
        <div class="detail-row">
            <div class="detail-label">Anomalies Detected</div>
            <div class="detail-value">${anomalyList}</div>
        </div>
    `;
    
    infoPanel.classList.remove('hidden');
}

initApp();
