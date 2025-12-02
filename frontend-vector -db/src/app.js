// WASM RAG - Minimal Vanilla JS Frontend
// Part 1 of app.js

// State
let vectorDB = null;
let documentParser = null;
let textChunker = null;
let wasmReady = false;

const EMBEDDING_DIM = 384;
const CHUNK_SIZE = 150;
const CHUNK_OVERLAP = 30;

// DOM Elements
const dropzone = document.getElementById("dropzone");
const fileInput = document.getElementById("fileInput");
const status = document.getElementById("status");
const loading = document.getElementById("loading");
const loadingText = document.getElementById("loadingText");
const documentsSection = document.getElementById("documentsSection");
const documentsList = document.getElementById("documentsList");
const searchInput = document.getElementById("searchInput");
const searchBtn = document.getElementById("searchBtn");
const resultsSection = document.getElementById("resultsSection");
const resultsList = document.getElementById("resultsList");
const exportBtn = document.getElementById("exportBtn");
const clearBtn = document.getElementById("clearBtn");

// Status helpers
function setStatus(message, type) {
  type = type || "info";
  status.innerHTML = "<span class=\"" + type + "\">" + message + "</span>";
}

function showLoading(text) {
  loadingText.textContent = text;
  loading.classList.add("show");
}

function hideLoading() {
  loading.classList.remove("show");
}

// Initialize WASM modules
async function initWasm() {
  try {
    setStatus("Loading WASM module...", "info");
    
    const wasm = await import("./wasm/wasm_vector_db.js");
    await wasm.default();
    
    vectorDB = new wasm.VectorDB(EMBEDDING_DIM);
    documentParser = new wasm.DocumentParser(3000);
    textChunker = new wasm.TextChunker(CHUNK_SIZE, CHUNK_OVERLAP);
    
    wasmReady = true;
    setStatus("WASM ready. Upload documents to begin.", "success");
    
    searchBtn.disabled = false;
    exportBtn.disabled = false;
    clearBtn.disabled = false;
    
  } catch (error) {
    console.error("WASM init error:", error);
    setStatus("WASM load error: " + error.message, "error");
  }
}

// Simple hash-based embedding (fallback)
function hashEmbedding(text) {
  const embedding = new Float32Array(EMBEDDING_DIM);
  const words = text.toLowerCase().split(/\s+/);
  
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    for (let j = 0; j < word.length; j++) {
      const idx = (word.charCodeAt(j) * 31 + j * 17 + i * 7) % EMBEDDING_DIM;
      embedding[idx] += 1.0 / (1 + j);
    }
  }
  
  let norm = 0;
  for (let i = 0; i < EMBEDDING_DIM; i++) {
    norm += embedding[i] * embedding[i];
  }
  norm = Math.sqrt(norm);
  if (norm > 0) {
    for (let i = 0; i < EMBEDDING_DIM; i++) {
      embedding[i] /= norm;
    }
  }
  
  return embedding;
}

async function getEmbedding(text) {
  return hashEmbedding(text);
}

// Process file
async function processFile(file) {
  if (!wasmReady) {
    setStatus("WASM not ready yet", "error");
    return;
  }
  
  showLoading("Parsing " + file.name + "...");
  
  try {
    const arrayBuffer = await file.arrayBuffer();
    const data = new Uint8Array(arrayBuffer);
    
    const resultJson = documentParser.parse(data, file.name);
    const parsed = JSON.parse(resultJson);
    
    showLoading("Chunking " + parsed.total_pages + " pages...");
    
    let chunkCount = 0;
    for (const page of parsed.pages) {
      const chunksJson = textChunker.chunk_text_sentences(page.text, file.name, page.page_number);
      const chunks = JSON.parse(chunksJson);
      
      for (const chunk of chunks) {
        showLoading("Embedding chunk " + (chunkCount + 1) + "...");
        
        const embedding = await getEmbedding(chunk.text);
        const id = file.name + "_p" + chunk.page_number + "_c" + chunk.chunk_index;
        
        vectorDB.add_chunk(id, chunk.text, embedding, file.name, chunk.page_number, chunk.chunk_index);
        chunkCount++;
      }
    }
    
    hideLoading();
    setStatus("Added " + file.name + ": " + chunkCount + " chunks", "success");
    updateDocumentsList();
    
  } catch (error) {
    hideLoading();
    setStatus("Error: " + error.message, "error");
    console.error(error);
  }
}

function updateDocumentsList() {
  if (!vectorDB) return;
  
  const docs = JSON.parse(vectorDB.get_documents());
  
  if (docs.length === 0) {
    documentsSection.style.display = "none";
    return;
  }
  
  documentsSection.style.display = "block";
  let html = "";
  for (const doc of docs) {
    html += "<div class=\"doc-item\"><div><span class=\"name\">" + doc.doc_name + "</span>";
    html += "<span class=\"meta\">" + doc.chunk_count + " chunks</span></div>";
    html += "<button onclick=\"removeDocument( + doc.doc_name.replace(/'/g, ') + )\">Remove</button></div>";
  }
  documentsList.innerHTML = html;
}

window.removeDocument = function(docName) {
  if (!vectorDB) return;
  vectorDB.remove_document(docName);
  setStatus("Removed " + docName, "info");
  updateDocumentsList();
};

async function performSearch() {
  const query = searchInput.value.trim();
  if (!query || !vectorDB) return;
  
  showLoading("Searching...");
  
  try {
    const embedding = await getEmbedding(query);
    const results = JSON.parse(vectorDB.search(embedding, 5));
    
    hideLoading();
    
    if (results.length === 0) {
      resultsSection.style.display = "none";
      setStatus("No results", "info");
      return;
    }
    
    resultsSection.style.display = "block";
    let html = "";
    for (const r of results) {
      html += "<div class=\"result-item\"><span class=\"score\">" + (r.score * 100).toFixed(1) + "%</span>";
      html += "<div class=\"text\">" + escapeHtml(r.text) + "</div>";
      html += "<div class=\"source\">" + r.metadata.doc_name + " p" + r.metadata.page_number + "</div></div>";
    }
    resultsList.innerHTML = html;
    setStatus("Found " + results.length + " results", "success");
    
  } catch (error) {
    hideLoading();
    setStatus("Search error: " + error.message, "error");
  }
}

function escapeHtml(text) {
  const div = document.createElement("div");
  div.textContent = text;
  return div.innerHTML;
}

function exportDatabase() {
  if (vectorDB) return;
  try {
    const json = vectorDB.serialize();
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "vectordb.json";
    a.click();
    URL.revokeObjectURL(url);
    setStatus("Exported", "success");
  } catch (e) {
    setStatus("Export error", "error");
  }
}

function clearDatabase() {
  if (vectorDB) return;
  if (confirm("Clear all documents?")) {
    vectorDB.clear();
    updateDocumentsList();
    resultsSection.style.display = "none";
    setStatus("Cleared", "info");
  }
}

// Event Listeners
dropzone.addEventListener("dragover", (e) => {
  e.preventDefault();
  dropzone.classList.add("dragover");
});

dropzone.addEventListener("dragleave", () => {
  dropzone.classList.remove("dragover");
});

dropzone.addEventListener("drop", async (e) => {
  e.preventDefault();
  dropzone.classList.remove("dragover");
  const files = Array.from(e.dataTransfer.files);
  for (const file of files) {
    await processFile(file);
  }
});

fileInput.addEventListener("change", async (e) => {
  const files = Array.from(e.target.files);
  for (const file of files) {
    await processFile(file);
  }
  e.target.value = "";
});

searchBtn.addEventListener("click", performSearch);
searchInput.addEventListener("keypress", (e) => {
  if (e.key === "Enter") performSearch();
});

exportBtn.addEventListener("click", exportDatabase);
clearBtn.addEventListener("click", clearDatabase);

// Initialize
initWasm();
