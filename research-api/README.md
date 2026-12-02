# Research API — initial executable baseline

Rust BM25 adapter, rank fusion helper, offline ranking evaluator, and HTTP API. This is not yet a hybrid or generative RAG implementation. Ask always abstains until a real generation and RSCT certification adapter is installed. No network/model calls or credentials are required for this baseline.

Set RESEARCH_CORPUS_PATH, RESEARCH_BIND_ADDR and (for evaluation) RESEARCH_QRELS_PATH in the process environment. Corpus JSON is an array of objects with id, title, abstract_text, source_url and tags. Qrels JSON is an array of objects with query and labels (paper ID to integer 0–3). No defaults for deployment values. Run from this directory:

    cargo test
    cargo run --bin research-api
    cargo run --bin evaluate

Routes: GET /health, POST /search with query and optional k, POST /ask (fail closed). Deploy behind an externally configured same-origin gateway with rate limits. Do not publicly expose the service directly. Existing Fuse search remains available. Corpus export, real dense and reranker adapters, human-reviewed qrels, generation, citation tests, RSCT, and production telemetry are outstanding. Do not claim benchmark improvements before measured.
