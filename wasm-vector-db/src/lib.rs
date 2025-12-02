use wasm_bindgen::prelude::*;

// Document parser module
pub mod parser;
pub use parser::{DocumentParser, ParsedDocument, ParsedPage};

// Vector search module for RAG queries
pub mod search;
pub use search::VectorSearch;

use serde::{Deserialize, Serialize};
use js_sys::Float32Array;
use std::collections::HashMap;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

/// Metadata for each document chunk
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ChunkMetadata {
    pub doc_name: String,
    pub page_number: u32,
    pub chunk_index: u32,
}

/// A single chunk with text, embedding and metadata
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Chunk {
    pub id: String,
    pub text: String,
    pub embedding: Vec<f32>,
    pub metadata: ChunkMetadata,
}

/// In-memory vector database
#[wasm_bindgen]
pub struct VectorDB {
    chunks: Vec<Chunk>,
    embedding_dim: usize,
}

#[wasm_bindgen]
impl VectorDB {
    /// Creates a new vector database
    #[wasm_bindgen(constructor)]
    pub fn new(embedding_dim: usize) -> VectorDB {
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        console_log!("VectorDB initialized with embedding dimension: {}", embedding_dim);

        VectorDB {
            chunks: Vec::new(),
            embedding_dim,
        }
    }

    /// Adds a chunk to the database
    #[wasm_bindgen]
    pub fn add_chunk(
        &mut self,
        id: String,
        text: String,
        embedding: Float32Array,
        doc_name: String,
        page_number: u32,
        chunk_index: u32,
    ) -> Result<(), JsValue> {
        let embedding_vec: Vec<f32> = embedding.to_vec();

        if embedding_vec.len() != self.embedding_dim {
            return Err(JsValue::from_str(&format!(
                "Invalid embedding dimension: expected {}, received {}",
                self.embedding_dim,
                embedding_vec.len()
            )));
        }

        let chunk = Chunk {
            id,
            text,
            embedding: embedding_vec,
            metadata: ChunkMetadata {
                doc_name,
                page_number,
                chunk_index,
            },
        };

        self.chunks.push(chunk);
        Ok(())
    }

    /// Adds multiple chunks in batch (more efficient)
    #[wasm_bindgen]
    pub fn add_chunks_batch(&mut self, chunks_json: &str) -> Result<u32, JsValue> {
        let chunks: Vec<Chunk> = serde_json::from_str(chunks_json)
            .map_err(|e| JsValue::from_str(&format!("JSON parsing error: {}", e)))?;

        let count = chunks.len() as u32;

        for chunk in chunks {
            if chunk.embedding.len() != self.embedding_dim {
                return Err(JsValue::from_str(&format!(
                    "Invalid embedding dimension for chunk {}: expected {}, received {}",
                    chunk.id,
                    self.embedding_dim,
                    chunk.embedding.len()
                )));
            }
            self.chunks.push(chunk);
        }

        console_log!("Added {} chunks in batch", count);
        Ok(count)
    }

    /// Computes cosine similarity between two vectors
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

    /// Searches for the k most similar chunks to a query embedding
    #[wasm_bindgen]
    pub fn search(&self, query_embedding: Float32Array, k: usize) -> Result<JsValue, JsValue> {
        let query_vec: Vec<f32> = query_embedding.to_vec();

        if query_vec.len() != self.embedding_dim {
            return Err(JsValue::from_str(&format!(
                "Invalid query dimension: expected {}, received {}",
                self.embedding_dim,
                query_vec.len()
            )));
        }

        // Compute similarity for all chunks
        let mut similarities: Vec<(usize, f32)> = self.chunks
            .iter()
            .enumerate()
            .map(|(i, chunk)| (i, Self::cosine_similarity(&query_vec, &chunk.embedding)))
            .collect();

        // Sort by descending similarity
        similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top k results
        let top_k: Vec<SearchResult> = similarities
            .into_iter()
            .take(k)
            .map(|(idx, score)| {
                let chunk = &self.chunks[idx];
                SearchResult {
                    id: chunk.id.clone(),
                    text: chunk.text.clone(),
                    score,
                    metadata: chunk.metadata.clone(),
                }
            })
            .collect();

        // Serialize results to JSON
        let json = serde_json::to_string(&top_k)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;

        Ok(JsValue::from_str(&json))
    }

    /// Searches with document filter
    #[wasm_bindgen]
    pub fn search_in_document(
        &self,
        query_embedding: Float32Array,
        doc_name: &str,
        k: usize,
    ) -> Result<JsValue, JsValue> {
        let query_vec: Vec<f32> = query_embedding.to_vec();

        if query_vec.len() != self.embedding_dim {
            return Err(JsValue::from_str("Invalid query dimension"));
        }

        let mut similarities: Vec<(usize, f32)> = self.chunks
            .iter()
            .enumerate()
            .filter(|(_, chunk)| chunk.metadata.doc_name == doc_name)
            .map(|(i, chunk)| (i, Self::cosine_similarity(&query_vec, &chunk.embedding)))
            .collect();

        similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let top_k: Vec<SearchResult> = similarities
            .into_iter()
            .take(k)
            .map(|(idx, score)| {
                let chunk = &self.chunks[idx];
                SearchResult {
                    id: chunk.id.clone(),
                    text: chunk.text.clone(),
                    score,
                    metadata: chunk.metadata.clone(),
                }
            })
            .collect();

        let json = serde_json::to_string(&top_k)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;

        Ok(JsValue::from_str(&json))
    }

    /// Returns the number of chunks in the database
    #[wasm_bindgen]
    pub fn size(&self) -> usize {
        self.chunks.len()
    }

    /// Returns the list of indexed documents
    #[wasm_bindgen]
    pub fn get_documents(&self) -> JsValue {
        let mut doc_stats: HashMap<String, DocumentStats> = HashMap::new();

        for chunk in &self.chunks {
            let entry = doc_stats
                .entry(chunk.metadata.doc_name.clone())
                .or_insert(DocumentStats {
                    doc_name: chunk.metadata.doc_name.clone(),
                    chunk_count: 0,
                    page_count: 0,
                    pages: Vec::new(),
                });

            entry.chunk_count += 1;
            if !entry.pages.contains(&chunk.metadata.page_number) {
                entry.pages.push(chunk.metadata.page_number);
            }
        }

        for stats in doc_stats.values_mut() {
            stats.page_count = stats.pages.len() as u32;
        }

        let docs: Vec<DocumentStats> = doc_stats.into_values().collect();
        let json = serde_json::to_string(&docs).unwrap_or_else(|_| "[]".to_string());
        JsValue::from_str(&json)
    }

    /// Removes all chunks from a document
    #[wasm_bindgen]
    pub fn remove_document(&mut self, doc_name: &str) -> u32 {
        let initial_len = self.chunks.len();
        self.chunks.retain(|chunk| chunk.metadata.doc_name != doc_name);
        let removed = initial_len - self.chunks.len();
        console_log!("Removed {} chunks from document '{}'", removed, doc_name);
        removed as u32
    }

    /// Clears the database
    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.chunks.clear();
        console_log!("Database cleared");
    }

    /// Serializes the database to JSON for storage
    #[wasm_bindgen]
    pub fn serialize(&self) -> Result<String, JsValue> {
        let db_data = SerializedDB {
            embedding_dim: self.embedding_dim,
            chunks: self.chunks.clone(),
        };

        serde_json::to_string(&db_data)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }

    /// Deserializes the database from JSON
    #[wasm_bindgen]
    pub fn deserialize(json: &str) -> Result<VectorDB, JsValue> {
        let db_data: SerializedDB = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Deserialization error: {}", e)))?;

        console_log!(
            "Database loaded: {} chunks, embedding dimension: {}",
            db_data.chunks.len(),
            db_data.embedding_dim
        );

        Ok(VectorDB {
            chunks: db_data.chunks,
            embedding_dim: db_data.embedding_dim,
        })
    }

    /// Returns a specific chunk by ID
    #[wasm_bindgen]
    pub fn get_chunk(&self, id: &str) -> Result<JsValue, JsValue> {
        match self.chunks.iter().find(|c| c.id == id) {
            Some(chunk) => {
                let json = serde_json::to_string(chunk)
                    .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;
                Ok(JsValue::from_str(&json))
            }
            None => Err(JsValue::from_str(&format!("Chunk '{}' not found", id))),
        }
    }
}

/// Search result
#[derive(Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub text: String,
    pub score: f32,
    pub metadata: ChunkMetadata,
}

/// Document statistics
#[derive(Serialize, Deserialize)]
struct DocumentStats {
    doc_name: String,
    chunk_count: u32,
    page_count: u32,
    #[serde(skip)]
    pages: Vec<u32>,
}

/// Structure for complete DB serialization
#[derive(Serialize, Deserialize)]
struct SerializedDB {
    embedding_dim: usize,
    chunks: Vec<Chunk>,
}

/// Utility for text chunking
#[wasm_bindgen]
pub struct TextChunker {
    chunk_size: usize,
    chunk_overlap: usize,
}

#[wasm_bindgen]
impl TextChunker {
    #[wasm_bindgen(constructor)]
    pub fn new(chunk_size: usize, chunk_overlap: usize) -> TextChunker {
        TextChunker {
            chunk_size,
            chunk_overlap,
        }
    }

    /// Splits text into chunks with overlap
    #[wasm_bindgen]
    pub fn chunk_text(&self, text: &str, doc_name: &str, page_number: u32) -> JsValue {
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut chunks: Vec<TextChunk> = Vec::new();

        if words.is_empty() {
            return JsValue::from_str("[]");
        }

        let mut start = 0;
        let mut chunk_index = 0;

        while start < words.len() {
            let end = std::cmp::min(start + self.chunk_size, words.len());
            let chunk_text = words[start..end].join(" ");

            chunks.push(TextChunk {
                text: chunk_text,
                doc_name: doc_name.to_string(),
                page_number,
                chunk_index,
                word_start: start,
                word_end: end,
            });

            if end >= words.len() {
                break;
            }

            start += self.chunk_size - self.chunk_overlap;
            chunk_index += 1;
        }

        let json = serde_json::to_string(&chunks).unwrap_or_else(|_| "[]".to_string());
        JsValue::from_str(&json)
    }

    /// Chunking with sentence boundaries
    #[wasm_bindgen]
    pub fn chunk_text_sentences(&self, text: &str, doc_name: &str, page_number: u32) -> JsValue {
        let sentences: Vec<&str> = text
            .split(|c| c == '.' || c == '!' || c == '?')
            .filter(|s| !s.trim().is_empty())
            .collect();

        let mut chunks: Vec<TextChunk> = Vec::new();
        let mut current_chunk = String::new();
        let mut current_word_count = 0;
        let mut chunk_index = 0;
        let mut word_start = 0;

        for sentence in sentences {
            let sentence = sentence.trim();
            let sentence_word_count = sentence.split_whitespace().count();

            if current_word_count + sentence_word_count > self.chunk_size && !current_chunk.is_empty() {
                chunks.push(TextChunk {
                    text: current_chunk.trim().to_string(),
                    doc_name: doc_name.to_string(),
                    page_number,
                    chunk_index,
                    word_start,
                    word_end: word_start + current_word_count,
                });

                word_start += current_word_count;
                current_chunk = String::new();
                current_word_count = 0;
                chunk_index += 1;
            }

            if !current_chunk.is_empty() {
                current_chunk.push_str(". ");
            }
            current_chunk.push_str(sentence);
            current_word_count += sentence_word_count;
        }

        if !current_chunk.is_empty() {
            chunks.push(TextChunk {
                text: current_chunk.trim().to_string(),
                doc_name: doc_name.to_string(),
                page_number,
                chunk_index,
                word_start,
                word_end: word_start + current_word_count,
            });
        }

        let json = serde_json::to_string(&chunks).unwrap_or_else(|_| "[]".to_string());
        JsValue::from_str(&json)
    }
}

#[derive(Serialize, Deserialize)]
struct TextChunk {
    text: String,
    doc_name: String,
    page_number: u32,
    chunk_index: u32,
    word_start: usize,
    word_end: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((VectorDB::cosine_similarity(&a, &b) - 1.0).abs() < 0.001);

        let c = vec![0.0, 1.0, 0.0];
        assert!((VectorDB::cosine_similarity(&a, &c)).abs() < 0.001);
    }
}
