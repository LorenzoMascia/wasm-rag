// WASM RAG - Query Interface
// Uses Rust/WASM for vector search, PHP proxy for OpenAI

// Configuration
const CONFIG = {
  // PHP proxy URL - change this to your server URL in production
  proxyUrl: "/api/chat",
  // Set to true to use PHP proxy, false for direct OpenAI calls
  useProxy: true
};

// State
let vectorSearch = null;
let wasmModule = null;
let wasmReady = false;

const EMBEDDING_DIM = 384;

// DOM Elements
const settingsToggle = document.getElementById("settingsToggle");
const settingsPanel = document.getElementById("settingsPanel");
const apiKeyInput = document.getElementById("apiKey");
const modelSelect = document.getElementById("modelSelect");
const topKSelect = document.getElementById("topK");
const dbUrlInput = document.getElementById("dbUrl");
const loadDbBtn = document.getElementById("loadDbBtn");
const loadFileBtn = document.getElementById("loadFileBtn");
const dbFileInput = document.getElementById("dbFileInput");
const status = document.getElementById("status");
const dbInfo = document.getElementById("dbInfo");
const chunkCountEl = document.getElementById("chunkCount");
const docCountEl = document.getElementById("docCount");
const embDimEl = document.getElementById("embDim");
const chatMessages = document.getElementById("chatMessages");
const loading = document.getElementById("loading");
const loadingText = document.getElementById("loadingText");
const queryInput = document.getElementById("queryInput");
const sendBtn = document.getElementById("sendBtn");

// Helpers
function setStatus(message, type) {
  type = type || "info";
  status.innerHTML = "<span class=\"" + type + "\">" + message + "</span>";
}

function showLoading(text) {
  loadingText.textContent = text || "Thinking...";
  loading.classList.add("show");
}

function hideLoading() {
  loading.classList.remove("show");
}

function escapeHtml(text) {
  const div = document.createElement("div");
  div.textContent = text;
  return div.innerHTML;
}

// Initialize WASM module
async function initWasm() {
  try {
    setStatus("Loading WASM module...", "info");
    wasmModule = await import("./wasm/wasm_vector_db.js");
    await wasmModule.default();
    wasmReady = true;

    // Show API key input only if not using proxy
    const apiKeyContainer = document.getElementById("apiKeyContainer");
    if (!CONFIG.useProxy && apiKeyContainer) {
      apiKeyContainer.style.display = "block";
    }

    const modeText = CONFIG.useProxy ? "(PHP proxy)" : "(direct API)";
    setStatus("WASM ready " + modeText + ". Load a database to start.", "success");
  } catch (error) {
    console.error("WASM init error:", error);
    setStatus("WASM load error: " + error.message, "error");
  }
}

// Settings toggle
settingsToggle.addEventListener("click", function() {
  settingsPanel.classList.toggle("show");
  settingsToggle.textContent = settingsPanel.classList.contains("show") ? "Hide Settings" : "Settings";
});

// Show settings by default
settingsPanel.classList.add("show");
settingsToggle.textContent = "Hide Settings";

// Load API key from localStorage
const savedApiKey = localStorage.getItem("openai_api_key");
if (savedApiKey) {
  apiKeyInput.value = savedApiKey;
}

apiKeyInput.addEventListener("change", function() {
  localStorage.setItem("openai_api_key", apiKeyInput.value);
});

// Load database from URL
async function loadDatabaseFromUrl(url) {
  if (!wasmReady) {
    setStatus("WASM not ready yet", "error");
    return;
  }

  showLoading("Loading database...");
  
  try {
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error("Failed to fetch: " + response.status);
    }
    const text = await response.text();
    loadDatabaseFromText(text);
  } catch (error) {
    hideLoading();
    setStatus("Error loading database: " + error.message, "error");
  }
}

// Load database from JSON text into WASM
function loadDatabaseFromText(jsonText) {
  try {
    // Create VectorSearch instance
    vectorSearch = new wasmModule.VectorSearch(EMBEDDING_DIM);
    vectorSearch.load_from_json(jsonText);
    
    // Get stats
    const chunkCount = vectorSearch.size();
    const embDim = vectorSearch.embedding_dim();
    const docsJson = vectorSearch.get_documents();
    const docs = JSON.parse(docsJson);
    
    // Update UI
    chunkCountEl.textContent = chunkCount;
    docCountEl.textContent = docs.length;
    embDimEl.textContent = embDim;
    dbInfo.classList.add("show");
    
    // Enable input
    queryInput.disabled = false;
    sendBtn.disabled = false;
    
    hideLoading();
    setStatus("Database loaded (WASM): " + chunkCount + " chunks from " + docs.length + " documents", "success");
    
  } catch (error) {
    hideLoading();
    setStatus("Error parsing database: " + error.message, "error");
  }
}

// Load database from file
async function loadDatabaseFromFile(file) {
  if (!wasmReady) {
    setStatus("WASM not ready yet", "error");
    return;
  }

  showLoading("Reading file...");
  
  try {
    const text = await file.text();
    loadDatabaseFromText(text);
  } catch (error) {
    hideLoading();
    setStatus("Error reading file: " + error.message, "error");
  }
}

// Build RAG prompt from search results
function buildRagPrompt(query, results) {
  let context = "Relevant document excerpts:\n\n";
  
  results.forEach(function(r, idx) {
    context += "--- Excerpt " + (idx + 1) + " (from " + r.metadata.doc_name + ", page " + r.metadata.page_number + ") ---\n";
    context += r.text + "\n\n";
  });
  
  const prompt = context + "---\n\nBased on the above excerpts, please answer the following question:\n\n" + query;
  
  return prompt;
}

// Call OpenAI API (via proxy or direct)
async function callOpenAI(prompt) {
  const model = modelSelect.value;

  const requestBody = {
    model: model,
    messages: [
      {
        role: "system",
        content: "You are a helpful assistant that answers questions based on provided document excerpts. If the answer cannot be found in the excerpts, say so clearly."
      },
      {
        role: "user",
        content: prompt
      }
    ],
    temperature: 0.7,
    max_tokens: 1000
  };

  let response;

  if (CONFIG.useProxy) {
    // Use PHP proxy - API key is on server
    response = await fetch(CONFIG.proxyUrl, {
      method: "POST",
      headers: {
        "Content-Type": "application/json"
      },
      body: JSON.stringify(requestBody)
    });
  } else {
    // Direct OpenAI call - requires API key in browser
    const apiKey = apiKeyInput.value.trim();
    if (!apiKey) {
      throw new Error("Please enter your OpenAI API key");
    }

    response = await fetch("https://api.openai.com/v1/chat/completions", {
      method: "POST",
      headers: {
        "Authorization": "Bearer " + apiKey,
        "Content-Type": "application/json"
      },
      body: JSON.stringify(requestBody)
    });
  }

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error?.message || "API request failed");
  }

  const data = await response.json();
  return data.choices[0].message.content;
}

// Add message to chat
function addMessage(content, role, sources) {
  const messageDiv = document.createElement("div");
  messageDiv.className = "message " + role;
  
  let html = "<div class=\"message-content\">" + escapeHtml(content) + "</div>";
  
  if (sources && sources.length > 0) {
    html += "<div class=\"sources\"><div class=\"sources-title\">Sources (WASM search):</div>";
    sources.forEach(function(s) {
      html += "<div class=\"source-item\">";
      html += "<span class=\"score\">" + (s.score * 100).toFixed(1) + "%</span> ";
      html += "<span class=\"doc\">" + s.metadata.doc_name + " p" + s.metadata.page_number + "</span>";
      html += "<div class=\"text\">" + escapeHtml(s.text.substring(0, 150)) + "...</div>";
      html += "</div>";
    });
    html += "</div>";
  }
  
  messageDiv.innerHTML = html;
  chatMessages.appendChild(messageDiv);
  chatMessages.scrollTop = chatMessages.scrollHeight;
}

// Handle query submission - uses WASM search
async function handleQuery() {
  const query = queryInput.value.trim();
  if (!query) return;
  
  if (!vectorSearch || vectorSearch.size() === 0) {
    setStatus("Please load a database first", "error");
    return;
  }
  
  // Add user message
  addMessage(query, "user");
  queryInput.value = "";
  
  showLoading("Searching documents (WASM)...");
  
  try {
    // Search using WASM - search_by_text computes embedding internally
    const k = parseInt(topKSelect.value);
    const resultsJson = vectorSearch.search_by_text(query, k);
    const results = JSON.parse(resultsJson);
    
    if (results.length === 0) {
      hideLoading();
      addMessage("No relevant documents found.", "assistant");
      setStatus("No results found", "info");
      return;
    }
    
    showLoading("Generating response...");
    
    // Build prompt and call OpenAI
    const prompt = buildRagPrompt(query, results);
    const response = await callOpenAI(prompt);
    
    hideLoading();
    
    // Add assistant message with sources
    addMessage(response, "assistant", results);
    setStatus("Response generated", "success");
    
  } catch (error) {
    hideLoading();
    setStatus("Error: " + error.message, "error");
    addMessage("Sorry, I encountered an error: " + error.message, "assistant");
  }
}

// Event Listeners
loadDbBtn.addEventListener("click", function() {
  const url = dbUrlInput.value.trim();
  if (url) {
    loadDatabaseFromUrl(url);
  }
});

loadFileBtn.addEventListener("click", function() {
  dbFileInput.click();
});

dbFileInput.addEventListener("change", function(e) {
  const file = e.target.files[0];
  if (file) {
    loadDatabaseFromFile(file);
  }
  e.target.value = "";
});

sendBtn.addEventListener("click", handleQuery);

queryInput.addEventListener("keypress", function(e) {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    handleQuery();
  }
});

// Auto-resize textarea
queryInput.addEventListener("input", function() {
  this.style.height = "auto";
  this.style.height = Math.min(this.scrollHeight, 150) + "px";
});

// Initialize WASM on load
initWasm();
