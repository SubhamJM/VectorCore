
# VectorCore

A lightweight vector database built from scratch in Rust.

VectorCore is a personal systems engineering project focused on
exploring vector search algorithms, database internals, persistent
storage, and concurrent programming.

## Features & Roadmap

### Search and Indexing

- [ ] Exact nearest-neighbor search
- [ ] HNSW indexing
- [ ] IVF indexing
- [ ] Cosine similarity, Euclidean distance, and dot product
- [ ] Metadata-filtered vector search

### Storage Engine

- [ ] Collection management
- [ ] Memory-mapped vector storage
- [ ] Write-ahead logging (WAL)
- [ ] Crash recovery
- [ ] Concurrent read and write operations

### API and Ecosystem

- [ ] REST API using Axum
- [ ] Python SDK
- [ ] Docker support
- [ ] Performance benchmarking against FAISS and Qdrant

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core database engine |
| Tokio | Asynchronous runtime |
| Axum | REST API |
| Rayon | Parallel computation |
| memmap2 | Memory-mapped storage |
| Serde | Serialization |
| Python | Client SDK and benchmarking |
| Docker | Containerization |
| Linux | Development environment |

## Project Goals

- Understand vector indexing algorithms through direct implementation.
- Explore database storage, durability, and recovery mechanisms.
- Learn high-performance and concurrent systems programming in Rust.
- Evaluate search accuracy, latency, throughput, and memory usage.

## Getting Started

Prerequisites: Rust and Cargo.

git clone https://github.com/<username>/VectorCore.git
cd VectorCore
cargo build
cargo test

## Development Status

VectorCore is currently under active development as a personal
learning and systems engineering project.
