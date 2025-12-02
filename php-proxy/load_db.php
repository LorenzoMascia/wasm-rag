<?php
/**
 * Vector Database Loader
 * 
 * Serves the vector database JSON file.
 * Place your vectordb.json in the same folder or configure path.
 */

// Load configuration
$config = require __DIR__ . '/config.php';

// CORS handling
$origin = $_SERVER['HTTP_ORIGIN'] ?? '';
if (in_array($origin, $config['allowed_origins'])) {
    header("Access-Control-Allow-Origin: $origin");
    header('Access-Control-Allow-Methods: GET, OPTIONS');
    header('Access-Control-Allow-Headers: Content-Type');
}

// Handle preflight
if ($_SERVER['REQUEST_METHOD'] === 'OPTIONS') {
    http_response_code(204);
    exit;
}

// Only allow GET
if ($_SERVER['REQUEST_METHOD'] !== 'GET') {
    http_response_code(405);
    header('Content-Type: application/json');
    echo json_encode(['error' => 'Method not allowed']);
    exit;
}

// Database file path - configure as needed
$dbFile = __DIR__ . '/vectordb.json';

if (!file_exists($dbFile)) {
    http_response_code(404);
    header('Content-Type: application/json');
    echo json_encode(['error' => 'Database not found. Upload vectordb.json to server.']);
    exit;
}

// Serve the database file
header('Content-Type: application/json; charset=utf-8');
header('Cache-Control: public, max-age=3600');
readfile($dbFile);
