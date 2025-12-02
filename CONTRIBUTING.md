# Contributing to WASM RAG

Thank you for your interest in contributing to WASM RAG! This document provides guidelines and instructions for contributing.

## Getting Started

### Prerequisites

- **Rust** (latest stable) with `wasm32-unknown-unknown` target
- **wasm-pack** for compiling Rust to WebAssembly
- **Node.js** 18+
- **PHP** 7.4+ with curl extension (optional, for proxy)

### Setting Up Development Environment

1. **Clone the repository**
   ```bash
   git clone https://github.com/your-username/wasm-rag.git
   cd wasm-rag
   ```

2. **Install Rust WASM target**
   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install wasm-pack
   ```

3. **Build the WASM module**
   ```bash
   cd wasm-vector-db
   wasm-pack build --target web --out-dir ../frontend-vector-db/src/wasm
   wasm-pack build --target web --out-dir ../frontend-rag/src/wasm
   ```

4. **Install frontend dependencies**
   ```bash
   cd frontend-vector-db && npm install
   cd ../frontend-rag && npm install
   ```

5. **Start development servers**
   ```bash
   # Terminal 1: Vector DB Builder
   cd frontend-vector-db && npm run dev

   # Terminal 2: RAG Query Interface
   cd frontend-rag && npm run dev

   # Terminal 3 (optional): PHP Proxy
   cd php-proxy && php -S localhost:8080
   ```

## How to Contribute

### Reporting Bugs

- Search existing issues to avoid duplicates
- Use the bug report template
- Include:
  - Browser and version
  - Steps to reproduce
  - Expected vs actual behavior
  - Console errors if applicable

### Suggesting Features

- Open an issue with the feature request template
- Describe the use case and expected behavior
- Discuss before implementing major changes

### Pull Requests

1. **Fork the repository** and create a branch from `main`
2. **Make your changes** following the code style guidelines
3. **Test your changes**:
   ```bash
   cd wasm-vector-db && cargo test
   ```
4. **Update documentation** if needed
5. **Submit a pull request** with a clear description

## Code Style Guidelines

### Rust

- Follow standard Rust conventions (`cargo fmt`)
- Use `cargo clippy` for linting
- Document public functions with doc comments
- Keep WASM bindings simple and efficient

### JavaScript

- Use vanilla JS (no frameworks in frontends)
- Prefer `const` over `let` when possible
- Use descriptive variable names
- Add comments for complex logic

### PHP

- Follow PSR-12 coding standard
- Validate all inputs
- Handle errors gracefully

## Project Structure

```
wasm-rag/
├── wasm-vector-db/       # Rust/WASM core module
│   ├── src/
│   │   ├── lib.rs        # VectorDB, TextChunker
│   │   ├── parser.rs     # Document parsing
│   │   └── search.rs     # Vector search for RAG
│   └── Cargo.toml
├── frontend-vector-db/   # Vector DB Builder UI
├── frontend-rag/         # RAG Query Interface UI
└── php-proxy/            # OpenAI API proxy
```

## Testing

### Rust Tests

```bash
cd wasm-vector-db
cargo test
```

### Manual Testing

1. Build WASM module
2. Start frontend dev servers
3. Upload test documents
4. Verify search functionality

## Commit Messages

Use conventional commit format:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation changes
- `refactor:` Code refactoring
- `test:` Adding tests
- `chore:` Maintenance tasks

Example: `feat: add HNSW index for faster search`

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Questions?

Open an issue or start a discussion. We're happy to help!
