# Script di build per Windows PowerShell
Write-Host "=== WASM RAG Build Script ===" -ForegroundColor Cyan

# Verifica wasm-pack
Write-Host "`nVerifica wasm-pack..." -ForegroundColor Yellow
if (!(Get-Command wasm-pack -ErrorAction SilentlyContinue)) {
    Write-Host "wasm-pack non trovato. Installazione..." -ForegroundColor Red
    cargo install wasm-pack
}

# Build WASM
Write-Host "`nCompilazione modulo WASM..." -ForegroundColor Yellow
Set-Location wasm-vector-db
wasm-pack build --target web --out-dir ../frontend/src/wasm
if ($LASTEXITCODE -ne 0) {
    Write-Host "Errore compilazione WASM!" -ForegroundColor Red
    exit 1
}
Set-Location ..

# Installa dipendenze frontend
Write-Host "`nInstallazione dipendenze frontend..." -ForegroundColor Yellow
Set-Location frontend
npm install
if ($LASTEXITCODE -ne 0) {
    Write-Host "Errore installazione npm!" -ForegroundColor Red
    exit 1
}

Write-Host "`n=== Build completato! ===" -ForegroundColor Green
Write-Host "Avvia con: cd frontend && npm run dev" -ForegroundColor Cyan
