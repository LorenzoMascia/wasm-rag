#!/bin/bash
# Script di build per Linux/macOS

echo "=== WASM RAG Build Script ==="

# Verifica wasm-pack
echo -e "\nVerifica wasm-pack..."
if ! command -v wasm-pack &> /dev/null; then
    echo "wasm-pack non trovato. Installazione..."
    cargo install wasm-pack
fi

# Build WASM
echo -e "\nCompilazione modulo WASM..."
cd wasm-vector-db
wasm-pack build --target web --out-dir ../frontend/src/wasm
if [ $? -ne 0 ]; then
    echo "Errore compilazione WASM!"
    exit 1
fi
cd ..

# Installa dipendenze frontend
echo -e "\nInstallazione dipendenze frontend..."
cd frontend
npm install
if [ $? -ne 0 ]; then
    echo "Errore installazione npm!"
    exit 1
fi

echo -e "\n=== Build completato! ==="
echo "Avvia con: cd frontend && npm run dev"
