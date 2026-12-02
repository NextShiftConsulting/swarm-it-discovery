# Research Discovery — RAG evaluation reference

Status: proposed, not yet benchmarked. Do not represent targets as observed results.

## Architecture
Preserve Gatsby, paper ingestion and topic taxonomy. Add a Rust hexagonal retrieval/evaluation service behind ports for corpus, lexical retrieval, embedding retrieval, reranking, generation, certification and telemetry. Keep existing Python pipeline intact during migration. Use the current Fuse.js search as a baseline. Add BM25, dense embeddings, reciprocal rank fusion (RRF), then a cross-encoder behind a reranker port. Record model and index versions. RSCT is an independent certification/abstention policy; compare gated and ungated runs on identical evidence. Never bypass production certification when unavailable. No cloud deployment or credential changes in this experiment.

## Benchmark
Freeze corpus with stable paper IDs, document hashes, source URLs and ingestion timestamp. Split queries by topic and source/time to prevent leakage. Human reviewers grade relevance 0–3; adjudicate disagreements, include ambiguous and unanswerable queries, and keep test labels blind to tuning. Seed fixture labels are synthetic, not human benchmark evidence. Compare Fuse.js, BM25, dense, hybrid RRF, hybrid plus reranker and gated generation. Report Recall@5/10/20, MRR@10, nDCG@10, claim-level citation entailment, citation coverage, faithfulness, answer correctness, abstention precision/recall, coverage and risk. No-relevant-document queries excluded from ranking aggregates and counted separately. Record paired improvements and bootstrap intervals. A working retrieval benchmark alone does not establish generation quality.

## Operational evidence
Report document/chunk counts, index bytes, indexing latency, distinct consenting users, concurrent load tested (not observed users), QPS, p50/p95/p99 latency, errors, token usage and measured/estimated cost per 1000 queries with pricing provenance. Keep quality and operational measurements in run manifests with corpus/index/model/commit hashes. Separate load-test data from real usage.

## Analytics
Current Gatsby config/package manifest show no Amplitude dependency/plugin. Verify live deployment, CloudFront logs and existing Amplitude projects before adding instrumentation. Use an opt-in analytics adapter, not a domain dependency. No raw queries, answer text, credentials or private document content in analytics. Use pseudonymous IDs subject to consent, approved retention and access policy. Events: research_search, search_results, paper_opened, citation_opened, answer_completed, answer_abstained, feedback_submitted. Properties: request ID, experiment arm, result count, topic ID, latency bucket, model/index version, reason code, token/cost bucket as appropriate. Server telemetry is authoritative for cost and latency. Product analytics tracks unique users, search-to-paper-open conversion, repeat visits, citation engagement and feedback; clicks are not ground-truth relevance.

## Acceptance
1. Inventory actual corpus and dependencies; verify service health and analytics configuration.
2. Implement reproducible offline retrieval baseline and variant runner; pin corpus, labels and configuration.
3. Independently review human labels and report held-out metrics with uncertainty.
4. Exercise grounded answers, citation support and abstention with and without RSCT.
5. Load test, record cost and latency, publish evidence and limitations.
6. Add consent-aware analytics only after workspace and deployment authority are confirmed.
7. Independent review and existing merge policy; no claim of production readiness until verified.
