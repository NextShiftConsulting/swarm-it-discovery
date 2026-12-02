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

## Owner directive — external configuration only (2026-12-02)
No credentials, project IDs, deployment-specific URLs, account IDs, or environment-specific values may be committed or embedded in source or browser bundles. Only binding names and protocol contracts belong in code. Use deployment environment variables or Cloudflare Worker bindings. No Gatsby-prefixed Amplitude key and no direct browser-to-Amplitude integration in this design.

Preferred path: browser sends consented, allowlisted events through an externally configured same-origin analytics route; a Cloudflare Worker proxies to Amplitude using AMPLITUDE_API_KEY as a Worker Secret. AMPLITUDE_INGEST_URL and allowed origin(s) are external configuration; AMPLITUDE_SECRET_KEY, if needed for historical analytics queries, is server-only and not needed for ingestion. Missing configuration disables analytics; there is no hardcoded fallback. Do not expose keys in responses, logs, build artifacts or source maps. Use r-swarm-auth/swarm_auth credential-plane procedures; never print credential values. Rate-limit public ingestion, validate event names/properties, cap request sizes, reject raw query/answer content, and enforce consent. CORS is not authentication. Use relative same-origin routes only when provisioned by operator; otherwise disable.

Cloudflare Worker source/registry belongs in cloudflare-utils under its existing registry rules (NEX-115); only the owner deploys. No new worker, binding, route, secret, account or cloud resource is provisioned by this PR. Verify existing Amplitude project and credential presence without reading values before provisioning. Review and test missing bindings, rejection of unapproved payloads, privacy, rate limits and no secret leakage. Existing deployment is documented as GitHub Actions → S3/CloudFront, not Netlify; confirm live configuration before changing routing.
