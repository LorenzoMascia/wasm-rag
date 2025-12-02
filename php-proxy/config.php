<?php
/**
 * OpenAI Proxy Configuration
 * 
 * SECURITY: Keep this file outside web root in production,
 * or use environment variables for the API key.
 */

return [
    // OpenAI API Key - set via environment variable or hardcode here
    'openai_api_key' => getenv('OPENAI_API_KEY') ?: 'sk-your-api-key-here',
    
    // Allowed models (whitelist)
    'allowed_models' => [
        'gpt-4o-mini',
        'gpt-4o',
        'gpt-4-turbo',
        'gpt-3.5-turbo',
    ],
    
    // Rate limiting (requests per minute per IP)
    'rate_limit' => 20,
    
    // Max tokens allowed per request
    'max_tokens' => 2000,
    
    // Allowed origins for CORS (add your frontend URLs)
    'allowed_origins' => [
        'http://localhost:5173',
        'http://localhost:5174',
        'http://127.0.0.1:5173',
        'http://127.0.0.1:5174',
    ],
];
