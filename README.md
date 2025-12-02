# WASM RAG - In-Browser Vector Database & RAG Query

A fully client-side RAG (Retrieval-Augmented Generation) application with two components:
1. **Vector DB Builder**: Create and manage vector databases from documents (PDF, DOCX, TXT)
2. **RAG Query Interface**: Query your documents using OpenAI with retrieval-augmented generation

All document parsing and vector operations run in the browser using Rust/WebAssembly.

## Features

### A. Vector Database Builder (`frontend-vector-db`)
- **Document Upload**: Drag & drop support for PDF, DOCX, TXT, MD, CSV files
- **Document Parsing**: All parsing done in Rust/WASM (no external JS libraries)
  - PDF parsing with `lopdf`
  - DOCX parsing with `zip` + `quick-xml`
  - Plain text files
- **Smart Chunking**: Text splitting with sentence boundaries (~500-1000 tokens) and configurable overlap
- **Vector Embeddings**: Hash-based embeddings (384 dimensions)
- **In-Memory Vector DB**: Cosine similarity search
- **Serialization**: Export database as JSON

### B. RAG Query Interface (`frontend-rag`)
- **Load Database**: From server URL (`/load_db`) or local JSON file
- **Semantic Search**: Retrieve top-K relevant chunks using cosine similarity
- **OpenAI Integration**: Generate answers using GPT-4, GPT-4o, or GPT-3.5
- **Source Attribution**: Shows which document chunks were used for the answer
- **Configurable**: Choose model, top-K, API endpoint

## Project Structure

```
wasm-rag/
├── wasm-vector-db/           # Rust/WASM module
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs            # VectorDB, TextChunker
│       ├── parser.rs         # DocumentParser (PDF, DOCX, TXT)
│       └── search.rs         # VectorSearch for RAG queries
├── frontend-vector-db/       # Vector DB Builder (vanilla JS)
│   ├── index.html            # Upload & index documents
│   ├── vite.config.js
│   ├── package.json
│   └── src/
│       ├── app.js            # Document processing logic
│       └── wasm/             # WASM module (compiled output)
├── frontend-rag/             # RAG Query Interface (vanilla JS)
│   ├── index.html            # Chat UI for querying
│   ├── vite.config.js
│   ├── package.json
│   └── src/
│       └── app.js            # RAG query logic + PHP proxy
├── php-proxy/                # PHP backend for OpenAI proxy
│   ├── config.php            # API key & configuration
│   ├── proxy.php             # OpenAI chat completions proxy
│   ├── load_db.php           # Serve vector database
│   └── .htaccess             # Apache URL rewriting
└── docs/
    └── VECTOR_DB_RUST.md     # Detailed Rust API documentation
```

## Requirements

- **Node.js** 18+
- **Rust** with `wasm32-unknown-unknown` target
- **wasm-pack** for compiling Rust to WASM
- **PHP** 7.4+ with curl extension (for proxy)

## Installation & Build

### 1. Install Rust WASM target

```bash
rustup target add wasm32-unknown-unknown
```

### 2. Install wasm-pack

```bash
cargo install wasm-pack
```

### 3. Build the WASM module

```bash
cd wasm-vector-db
wasm-pack build --target web --out-dir ../frontend-vector-db/src/wasm
```

### 4. Install frontend dependencies

**Vector DB Builder:**
```bash
cd frontend-vector-db
npm install
npm run dev
```
Available at `http://localhost:5173`

**RAG Query Interface:**
```bash
cd frontend-rag
npm install
npm run dev
```
Available at `http://localhost:5174`

### 5. Set up PHP Proxy (Production)

```bash
cd php-proxy

# Configure API key (edit config.php or set environment variable)
export OPENAI_API_KEY="sk-your-api-key"

# Start PHP built-in server (development)
php -S localhost:8080

# Or deploy to Apache/Nginx with PHP-FPM
```

**Configuration (`config.php`):**
```php
return [
    'openai_api_key' => getenv('OPENAI_API_KEY') ?: 'sk-your-key',
    'allowed_models' => ['gpt-4o-mini', 'gpt-4o', 'gpt-4-turbo'],
    'rate_limit' => 20,  // requests per minute per IP
    'max_tokens' => 2000,
];
```

## Testing

### Rust Tests

```bash
cd wasm-vector-db
cargo test
```

### End-to-End Testing

**Step 1: Build Vector Database**
1. Open Vector DB Builder at `http://localhost:5173`
2. Drag & drop documents (PDF, DOCX, or TXT)
3. Wait for parsing, chunking, and embedding
4. Click "Export DB" to download `vectordb.json`

**Step 2: Query with RAG**
1. Open RAG Query Interface at `http://localhost:5174`
2. Enter your OpenAI API key in Settings
3. Click "Load from File" and select `vectordb.json`
4. Ask questions about your documents!

## Usage

### A. Vector DB Builder Workflow

1. **Upload Documents**: Drag files into the drop zone or click "Select Files"
2. **Processing**: Documents are parsed → chunked → embedded automatically
3. **Search**: Test with semantic search
4. **Export**: Save the vector database as JSON

### B. RAG Query Workflow

1. **Configure**: Enter OpenAI API key, select model and top-K
2. **Load Database**: From URL (`/load_db`) or local JSON file
3. **Query**: Ask questions in natural language
4. **Review**: See AI response with source citations

### JavaScript API

```javascript
// Initialize WASM module
const wasm = await import('./wasm/wasm_vector_db.js');
await wasm.default();

// Create vector database (384 = embedding dimension)
const db = new wasm.VectorDB(384);

// Create document parser
const parser = new wasm.DocumentParser(3000); // virtual page size

// Parse a document
const data = new Uint8Array(await file.arrayBuffer());
const parsed = JSON.parse(parser.parse(data, file.name));

// Create text chunker
const chunker = new wasm.TextChunker(150, 30); // chunk_size, overlap

// Chunk text
const chunks = JSON.parse(chunker.chunk_text_sentences(text, docName, pageNum));

// Add chunk to database
db.add_chunk(id, text, embedding, docName, pageNumber, chunkIndex);

// Search (returns JSON string)
const results = JSON.parse(db.search(queryEmbedding, 5));

// Serialize/Deserialize
const json = db.serialize();
const loadedDb = wasm.VectorDB.deserialize(json);
```

### Data Structures

```typescript
// Search result
interface SearchResult {
  id: string;
  text: string;
  score: number;        // 0.0 - 1.0 (cosine similarity)
  metadata: {
    doc_name: string;
    page_number: number;
    chunk_index: number;
  };
}

// Parsed document
interface ParsedDocument {
  file_name: string;
  file_type: string;    // "pdf", "docx", "txt"
  pages: ParsedPage[];
  total_pages: number;
}
```

## Technical Notes

- **Embedding Dimension**: 384 (compatible with all-MiniLM-L6-v2 if you add ONNX support)
- **Search Complexity**: O(n) linear scan - suitable for <100k chunks
- **JS Fallback**: A JavaScript stub is provided for development without compiled WASM
- **Chunking**: Respects sentence boundaries when possible
- **Similarity**: Cosine similarity for ranking results

## Limitations

- **In-Memory Only**: No persistent storage (export/import via JSON)
- **Linear Search**: Not suitable for millions of vectors
- **Single-Threaded**: WASM doesn't support native threading
- **PDF Parsing**: Basic text extraction (no OCR, no complex layouts)

## RAG Query API (WASM)

The RAG query interface uses the `VectorSearch` class from the WASM module for efficient search.

### Loading a Database

```javascript
// Initialize WASM module
const wasm = await import('./wasm/wasm_vector_db.js');
await wasm.default();

// Create VectorSearch instance and load database
const vectorSearch = new wasm.VectorSearch(384);

// Load from JSON string (fetched from server or file)
const response = await fetch("/load_db");
const jsonText = await response.text();
vectorSearch.load_from_json(jsonText);

// Check stats
console.log("Chunks:", vectorSearch.size());
console.log("Embedding dim:", vectorSearch.embedding_dim());
console.log("Documents:", vectorSearch.get_documents());
```

### Search (Top-K) - All in WASM

```javascript
// Search by text - embedding computed internally in Rust
const resultsJson = vectorSearch.search_by_text("What is machine learning?", 5);
const results = JSON.parse(resultsJson);

// Each result contains:
// { id, text, score, metadata: { doc_name, page_number, chunk_index } }
results.forEach(r => {
  console.log(`[${(r.score * 100).toFixed(1)}%] ${r.metadata.doc_name}: ${r.text.substring(0, 100)}...`);
});
```

### Alternative: Manual Embedding + Search

```javascript
// Compute embedding manually (if needed for custom processing)
const embedding = vectorSearch.compute_query_embedding("my query");

// Search with pre-computed embedding
const resultsJson = vectorSearch.search(embedding, 5);
```

### OpenAI Integration

```javascript
// Build RAG prompt from search results
const context = results.map(r => r.text).join("\n\n");
const prompt = `Document excerpts:\n${context}\n\nQuestion: ${userQuery}`;

// Call OpenAI
const response = await fetch("https://api.openai.com/v1/chat/completions", {
  method: "POST",
  headers: {
    "Authorization": `Bearer ${API_KEY}`,
    "Content-Type": "application/json"
  },
  body: JSON.stringify({
    model: "gpt-4o-mini",
    messages: [{ role: "user", content: prompt }]
  })
});

const data = await response.json();
const answer = data.choices[0].message.content;
```

## Server Integration

To serve the database from a server, implement `/load_db` endpoint:

```javascript
// Express.js example
app.get("/load_db", (req, res) => {
  const db = fs.readFileSync("vectordb.json");
  res.json(JSON.parse(db));
});
```

## Future Improvements

- [ ] HNSW index for O(log n) approximate search
- [ ] Vector quantization to reduce memory usage
- [ ] SIMD support for faster similarity computation
- [ ] IndexedDB persistence
- [ ] ONNX Runtime Web integration for real embeddings
- [ ] Streaming responses from OpenAI
- [ ] Multi-turn conversation support

## License

MIT
