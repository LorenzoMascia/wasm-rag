<?php
/**
 * OpenAI API Proxy
 * 
 * Proxies chat completion requests to OpenAI API.
 * Keeps API key server-side for security.
 * 
 * Usage: POST /proxy.php
 * Body: { "model": "gpt-4o-mini", "messages": [...], "temperature": 0.7 }
 */

// Load configuration
$config = require __DIR__ . '/config.php';

// Set headers
header('Content-Type: application/json; charset=utf-8');

// CORS handling
$origin = $_SERVER['HTTP_ORIGIN'] ?? '';
if (in_array($origin, $config['allowed_origins'])) {
    header("Access-Control-Allow-Origin: $origin");
    header('Access-Control-Allow-Methods: POST, OPTIONS');
    header('Access-Control-Allow-Headers: Content-Type');
    header('Access-Control-Max-Age: 86400');
}

// Handle preflight
if ($_SERVER['REQUEST_METHOD'] === 'OPTIONS') {
    http_response_code(204);
    exit;
}

// Only allow POST
if ($_SERVER['REQUEST_METHOD'] !== 'POST') {
    http_response_code(405);
    echo json_encode(['error' => 'Method not allowed']);
    exit;
}

// Get request body
$input = file_get_contents('php://input');
$data = json_decode($input, true);

if (!$data) {
    http_response_code(400);
    echo json_encode(['error' => 'Invalid JSON body']);
    exit;
}

// Validate model
$model = $data['model'] ?? 'gpt-4o-mini';
if (!in_array($model, $config['allowed_models'])) {
    http_response_code(400);
    echo json_encode(['error' => 'Model not allowed: ' . $model]);
    exit;
}

// Validate messages
if (!isset($data['messages']) || !is_array($data['messages'])) {
    http_response_code(400);
    echo json_encode(['error' => 'Messages array required']);
    exit;
}

// Build OpenAI request
$openaiRequest = [
    'model' => $model,
    'messages' => $data['messages'],
    'temperature' => $data['temperature'] ?? 0.7,
    'max_tokens' => min($data['max_tokens'] ?? 1000, $config['max_tokens']),
];

// Call OpenAI API
$ch = curl_init('https://api.openai.com/v1/chat/completions');

curl_setopt_array($ch, [
    CURLOPT_RETURNTRANSFER => true,
    CURLOPT_POST => true,
    CURLOPT_POSTFIELDS => json_encode($openaiRequest),
    CURLOPT_HTTPHEADER => [
        'Content-Type: application/json',
        'Authorization: Bearer ' . $config['openai_api_key'],
    ],
    CURLOPT_TIMEOUT => 60,
]);

$response = curl_exec($ch);
$httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
$error = curl_error($ch);
curl_close($ch);

// Handle curl errors
if ($error) {
    http_response_code(500);
    echo json_encode(['error' => 'Request failed: ' . $error]);
    exit;
}

// Forward response
http_response_code($httpCode);
echo $response;
