//! Vector search module for RAG queries
//! Provides efficient cosine similarity search over serialized vector databases

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

/// A chunk stored in the search index
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SearchChunk {
    pub id: String,
    pub text: String,
    pub embedding: Vec<f32>,
    pub metadata: ChunkMetadata,
}

/// Metadata associated with a chunk
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ChunkMetadata {
    pub doc_name: String,
    pub page_number: u32,
    pub chunk_index: u32,
}

/// Search result with similarity score
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SearchResult {
    pub id: String,
    pub text: String,
    pub score: f32,
    pub metadata: ChunkMetadata,
}

/// Serialized database format
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SerializedDB {
    pub embedding_dim: usize,
    pub chunks: Vec<SearchChunk>,
}

/// Vector search engine for RAG queries
/// Loads a serialized vector database and performs cosine similarity search
#[wasm_bindgen]
pub struct VectorSearch {
    embedding_dim: usize,
    chunks: Vec<SearchChunk>,
}

#[wasm_bindgen]
impl VectorSearch {
    /// Create a new empty VectorSearch instance
    #[wasm_bindgen(constructor)]
    pub fn new(embedding_dim: usize) -> VectorSearch {
        VectorSearch {
            embedding_dim,
            chunks: Vec::new(),
        }
    }

    /// Load a vector database from JSON string
    #[wasm_bindgen]
    pub fn load_from_json(&mut self, json: &str) -> Result<(), JsValue> {
        let db: SerializedDB = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("JSON parse error: {}", e)))?;
        
        self.embedding_dim = db.embedding_dim;
        self.chunks = db.chunks;
        Ok(())
    }

    /// Load chunks from a JSON array
    #[wasm_bindgen]
    pub fn load_chunks(&mut self, json: &str) -> Result<(), JsValue> {
        let chunks: Vec<SearchChunk> = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("JSON parse error: {}", e)))?;
        
        if let Some(first) = chunks.first() {
            self.embedding_dim = first.embedding.len();
        }
        self.chunks = chunks;
        Ok(())
    }

    /// Get the number of chunks
    #[wasm_bindgen]
    pub fn size(&self) -> usize {
        self.chunks.len()
    }

    /// Get the embedding dimension
    #[wasm_bindgen]
    pub fn embedding_dim(&self) -> usize {
        self.embedding_dim
    }

    /// Get unique document names as JSON array
    #[wasm_bindgen]
    pub fn get_documents(&self) -> String {
        let mut docs: Vec<&str> = self.chunks.iter()
            .map(|c| c.metadata.doc_name.as_str())
            .collect();
        docs.sort();
        docs.dedup();
        serde_json::to_string(&docs).unwrap_or_else(|_| "[]".to_string())
    }

    /// Search for top-K similar chunks using cosine similarity
    #[wasm_bindgen]
    pub fn search(&self, query_embedding: &[f32], k: usize) -> String {
        if query_embedding.len() != self.embedding_dim {
            return "[]".to_string();
        }

        let mut scored: Vec<(f32, &SearchChunk)> = self.chunks.iter()
            .map(|chunk| {
                let score = cosine_similarity(query_embedding, &chunk.embedding);
                (score, chunk)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let results: Vec<SearchResult> = scored.into_iter()
            .take(k)
            .map(|(score, chunk)| SearchResult {
                id: chunk.id.clone(),
                text: chunk.text.clone(),
                score,
                metadata: chunk.metadata.clone(),
            })
            .collect();

        serde_json::to_string(&results).unwrap_or_else(|_| "[]".to_string())
    }

    /// Search within a specific document only
    #[wasm_bindgen]
    pub fn search_in_document(&self, query_embedding: &[f32], doc_name: &str, k: usize) -> String {
        if query_embedding.len() != self.embedding_dim {
            return "[]".to_string();
        }

        let mut scored: Vec<(f32, &SearchChunk)> = self.chunks.iter()
            .filter(|chunk| chunk.metadata.doc_name == doc_name)
            .map(|chunk| {
                let score = cosine_similarity(query_embedding, &chunk.embedding);
                (score, chunk)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let results: Vec<SearchResult> = scored.into_iter()
            .take(k)
            .map(|(score, chunk)| SearchResult {
                id: chunk.id.clone(),
                text: chunk.text.clone(),
                score,
                metadata: chunk.metadata.clone(),
            })
            .collect();

        serde_json::to_string(&results).unwrap_or_else(|_| "[]".to_string())
    }

    /// Compute hash-based embedding for a query string
    #[wasm_bindgen]
    pub fn compute_query_embedding(&self, text: &str) -> Vec<f32> {
        let mut embedding = vec![0.0f32; self.embedding_dim];
        let lowercase = text.to_lowercase();
        let words: Vec<&str> = lowercase.split_whitespace().collect();

        for (i, word) in words.iter().enumerate() {
            for (j, ch) in word.chars().enumerate() {
                let idx = ((ch as usize) * 31 + j * 17 + i * 7) % self.embedding_dim;
                embedding[idx] += 1.0 / (1.0 + j as f32);
            }
        }

        // Normalize
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in embedding.iter_mut() {
                *x /= norm;
            }
        }

        embedding
    }

    /// Convenience method: search by text query
    #[wasm_bindgen]
    pub fn search_by_text(&self, query: &str, k: usize) -> String {
        let embedding = self.compute_query_embedding(query);
        self.search(&embedding, k)
    }

    /// Clear all chunks from memory
    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.chunks.clear();
    }
}

/// Compute cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let mut dot_product = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;

    for i in 0..a.len() {
        dot_product += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }

    let norm_a = norm_a.sqrt();
    let norm_b = norm_b.sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot_product / (norm_a * norm_b)
}
