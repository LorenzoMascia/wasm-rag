# VectorDB - Rust/WASM Module

Technical documentation for the Rust module that implements the in-memory vector database compiled to WebAssembly.

## Overview

The `wasm-vector-db` module provides a high-performance vector database that runs entirely in the browser thanks to WebAssembly. It includes three main components:

1. **VectorDB** - Vector database with similarity search
2. **TextChunker** - Utility for splitting texts into chunks
3. **DocumentParser** - PDF, DOCX, and TXT document parsing

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Browser (JavaScript)                    │
├─────────────────────────────────────────────────────────────┤
│                     wasm-bindgen Bridge                      │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│   ┌───────────────┐  ┌─────────────┐  ┌────────────────┐    │
│   │   VectorDB    │  │ TextChunker │  │ DocumentParser │    │
│   ├───────────────┤  ├─────────────┤  ├────────────────┤    │
│   │ - chunks      │  │ - chunk_size│  │ - parse_pdf    │    │
│   │ - search      │  │ - overlap   │  │ - parse_docx   │    │
│   │ - serialize   │  │             │  │ - parse_txt    │    │
│   └───────────────┘  └─────────────┘  └────────────────┘    │
│                                                              │
│                    Rust/WebAssembly                          │
└─────────────────────────────────────────────────────────────┘
```

## Data Structures

### ChunkMetadata

Metadata associated with each text chunk.

```rust
pub struct ChunkMetadata {
    pub doc_name: String,      // Source document name
    pub page_number: u32,      // Page number (1-indexed)
    pub chunk_index: u32,      // Chunk index within the page
}
```

### Chunk

Base storage unit in the vector database.

```rust
pub struct Chunk {
    pub id: String,                    // Unique ID (e.g., "doc.pdf_p1_c0")
    pub text: String,                  // Original chunk text
    pub embedding: Vec<f32>,           // Embedding vector (384 dimensions)
    pub metadata: ChunkMetadata,       // Associated metadata
}
```

### SearchResult

Result returned from a search query.

```rust
pub struct SearchResult {
    pub id: String,                    // Found chunk ID
    pub text: String,                  // Chunk text
    pub score: f32,                    // Similarity score (0.0 - 1.0)
    pub metadata: ChunkMetadata,       // Chunk metadata
}
```

## VectorDB

### Constructor

```rust
#[wasm_bindgen(constructor)]
pub fn new(embedding_dim: usize) -> VectorDB
```

Creates a new empty vector database.

**Parameters:**
- `embedding_dim`: Embedding vector dimension (e.g., 384 for MiniLM)

**JavaScript Example:**
```javascript
const db = new VectorDB(384);
```

### Insertion Methods

#### add_chunk

```rust
pub fn add_chunk(
    &mut self,
    id: String,
    text: String,
    embedding: Float32Array,
    doc_name: String,
    page_number: u32,
    chunk_index: u32,
) -> Result<(), JsValue>
```

Adds a single chunk to the database.

**Parameters:**
- `id`: Unique chunk identifier
- `text`: Chunk text
- `embedding`: Embedding vector as `Float32Array`
- `doc_name`: Source document name
- `page_number`: Page number
- `chunk_index`: Progressive chunk index

**Validation:**
- Verifies that `embedding.length == embedding_dim`
- Error if dimension doesn't match

**JavaScript Example:**
```javascript
const embedding = new Float32Array(384);
// ... populate embedding ...
db.add_chunk(
    "report.pdf_p1_c0",
    "This is the text of the first chunk",
    embedding,
    "report.pdf",
    1,
    0
);
```

#### add_chunks_batch

```rust
pub fn add_chunks_batch(&mut self, chunks_json: &str) -> Result<u32, JsValue>
```

Adds multiple chunks in a single operation (more efficient for large volumes).

**Parameters:**
- `chunks_json`: JSON array of Chunk objects

**Returns:** Number of chunks added

**JavaScript Example:**
```javascript
const chunks = [
    { id: "doc_p1_c0", text: "...", embedding: [...], metadata: {...} },
    { id: "doc_p1_c1", text: "...", embedding: [...], metadata: {...} }
];
const count = db.add_chunks_batch(JSON.stringify(chunks));
```

### Search Methods

#### search

```rust
pub fn search(
    &self,
    query_embedding: Float32Array,
    k: usize
) -> Result<JsValue, JsValue>
```

Searches for the `k` most similar chunks to the query vector.

**Algorithm:**
1. Computes cosine similarity between query and each chunk
2. Sorts by descending similarity
3. Returns top-k results

**Complexity:** O(n) where n = number of chunks

**JavaScript Example:**
```javascript
const queryEmbedding = await getEmbedding("What is the revenue?");
const resultsJson = db.search(queryEmbedding, 5);
const results = JSON.parse(resultsJson);

results.forEach(r => {
    console.log(`[${r.score.toFixed(2)}] ${r.text}`);
});
```

#### search_in_document

```rust
pub fn search_in_document(
    &self,
    query_embedding: Float32Array,
    doc_name: &str,
    k: usize,
) -> Result<JsValue, JsValue>
```

Search filtered by specific document.

**JavaScript Example:**
```javascript
const results = db.search_in_document(queryEmb, "report_2024.pdf", 3);
```

### Cosine Similarity

```rust
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32
```

Computes the cosine similarity between two vectors.

**Formula:**
```
            Σ(aᵢ × bᵢ)
sim(a,b) = ─────────────
           ||a|| × ||b||
```

**Properties:**
- Range: [-1, 1] (with normalized vectors: [0, 1])
- 1.0 = identical
- 0.0 = orthogonal
- -1.0 = opposite

**Optimized Implementation:**
```rust
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let mut dot_product = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;

    for i in 0..a.len() {
        dot_product += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }

    dot_product / (norm_a.sqrt() * norm_b.sqrt())
}
```

### Management Methods

#### size

```rust
pub fn size(&self) -> usize
```

Returns the total number of chunks in the database.

#### get_documents

```rust
pub fn get_documents(&self) -> JsValue
```

Returns statistics about indexed documents.

**JSON Output:**
```json
[
    {
        "doc_name": "report.pdf",
        "chunk_count": 45,
        "page_count": 12
    }
]
```

#### remove_document

```rust
pub fn remove_document(&mut self, doc_name: &str) -> u32
```

Removes all chunks from a document.

**Returns:** Number of chunks removed

#### clear

```rust
pub fn clear(&mut self)
```

Completely empties the database.

### Serialization

#### serialize

```rust
pub fn serialize(&self) -> Result<String, JsValue>
```

Serializes the entire database to JSON.

**Format:**
```json
{
    "embedding_dim": 384,
    "chunks": [
        {
            "id": "doc_p1_c0",
            "text": "...",
            "embedding": [0.1, -0.2, ...],
            "metadata": {
                "doc_name": "doc.pdf",
                "page_number": 1,
                "chunk_index": 0
            }
        }
    ]
}
```

#### deserialize

```rust
pub fn deserialize(json: &str) -> Result<VectorDB, JsValue>
```

Loads a database from serialized JSON.

**JavaScript Example:**
```javascript
// Save
const json = db.serialize();
localStorage.setItem('vectordb', json);

// Load
const saved = localStorage.getItem('vectordb');
const db = VectorDB.deserialize(saved);
```

---

## TextChunker

Utility for splitting texts into chunks of controlled size.

### Constructor

```rust
#[wasm_bindgen(constructor)]
pub fn new(chunk_size: usize, chunk_overlap: usize) -> TextChunker
```

**Parameters:**
- `chunk_size`: Maximum number of words per chunk
- `chunk_overlap`: Overlapping words between consecutive chunks

**Example:**
```javascript
const chunker = new TextChunker(150, 30);  // ~500 tokens, 30 words overlap
```

### chunk_text

```rust
pub fn chunk_text(
    &self,
    text: &str,
    doc_name: &str,
    page_number: u32
) -> JsValue
```

Splits text into chunks based on word count.

**Algorithm:**
```
Text: "A B C D E F G H I J" (chunk_size=4, overlap=2)

Chunk 0: [A B C D]     (start=0, end=4)
Chunk 1: [C D E F]     (start=2, end=6)  ← overlap with C,D
Chunk 2: [E F G H]     (start=4, end=8)
Chunk 3: [G H I J]     (start=6, end=10)
```

### chunk_text_sentences

```rust
pub fn chunk_text_sentences(
    &self,
    text: &str,
    doc_name: &str,
    page_number: u32
) -> JsValue
```

Chunking that respects sentence boundaries.

**Behavior:**
- Splits by `.`, `!`, `?`
- Accumulates sentences until reaching `chunk_size`
- Never splits a sentence in half

**JSON Output:**
```json
[
    {
        "text": "First sentence. Second sentence",
        "doc_name": "doc.pdf",
        "page_number": 1,
        "chunk_index": 0,
        "word_start": 0,
        "word_end": 45
    }
]
```

---

## DocumentParser

Parses PDF, DOCX, and TXT files entirely in WASM.

### Constructor

```rust
#[wasm_bindgen(constructor)]
pub fn new(virtual_page_size: Option<usize>) -> DocumentParser
```

**Parameters:**
- `virtual_page_size`: Character count for virtual pages in DOCX/TXT (default: 3000)

### parse

```rust
pub fn parse(&self, data: &[u8], file_name: &str) -> Result<JsValue, JsValue>
```

Parses a document from binary data.

**Supported formats:** PDF, DOCX, TXT, MD, CSV

**JavaScript Example:**
```javascript
const parser = new DocumentParser(3000);
const file = await fetch('document.pdf');
const data = new Uint8Array(await file.arrayBuffer());
const result = JSON.parse(parser.parse(data, 'document.pdf'));

console.log(`Parsed ${result.total_pages} pages`);
```

### ParsedDocument Structure

```typescript
interface ParsedDocument {
    file_name: string;
    file_type: string;      // "pdf", "docx", "txt"
    pages: ParsedPage[];
    total_pages: number;
}

interface ParsedPage {
    page_number: number;
    text: string;
}
```

### detect_file_type

```rust
pub fn detect_file_type(data: &[u8]) -> String
```

Detects file type from magic bytes (PDF: `%PDF`, DOCX: `PK`).

---

## Rust Dependencies

```toml
[dependencies]
wasm-bindgen = "0.2.92"        # JS/WASM bridge
js-sys = "0.3.69"              # JavaScript types
serde = "1.0"                  # Serialization
serde_json = "1.0"             # JSON
console_error_panic_hook = "0.1.7"  # Debug panics

# Document parsing
lopdf = "0.31"                 # PDF parsing
zip = "0.6"                    # DOCX (ZIP) handling
quick-xml = "0.31"             # XML parsing for DOCX
```

## Compilation

```bash
# Install wasm-pack
cargo install wasm-pack

# Compile for browser
wasm-pack build --target web --out-dir ../frontend/src/wasm

# Output:
# - wasm_vector_db.js      (glue code)
# - wasm_vector_db_bg.wasm (binary)
# - wasm_vector_db.d.ts    (TypeScript types)
```

## Optimizations

The module is compiled with:

```toml
[profile.release]
opt-level = "s"    # Optimize for size
lto = true         # Link-Time Optimization
```

**Typical Performance:**
- Search on 10,000 chunks: ~5-10ms
- Single chunk insertion: <1ms
- Serialization of 10,000 chunks: ~50ms

## Tests

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((VectorDB::cosine_similarity(&a, &b) - 1.0).abs() < 0.001);

        let c = vec![0.0, 1.0, 0.0];
        assert!(VectorDB::cosine_similarity(&a, &c).abs() < 0.001);
    }
}
```

Run with:
```bash
cargo test
```

## Limitations

- **In-memory**: All data is in RAM, no native persistence
- **Linear search**: O(n) - not suitable for millions of chunks
- **Single-threaded**: WASM doesn't support native threading

## Future Extensions

- [ ] HNSW index for approximate search O(log n)
- [ ] Vector quantization to reduce memory
- [ ] SIMD support for similarity computation
- [ ] Sharding for distributed databases
