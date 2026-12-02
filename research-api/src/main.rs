use axum::{extract::{State, DefaultBodyLimit}, http::StatusCode, routing::{get, post}, Json, Router};
use research_api::{Bm25, Paper, RetrievalPort};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, sync::Arc, time::Instant};

#[derive(Deserialize)]
struct Query { query: String, k: Option<usize> }

async fn search(State(index): State<Arc<Bm25>>, Json(q): Json<Query>) -> Result<Json<Value>, StatusCode> {
    if q.query.trim().is_empty() || q.query.len()>2048 || !(1..=100).contains(&q.k.unwrap_or(10)) { return Err(StatusCode::BAD_REQUEST); }
    let start=Instant::now();
    let hits=index.retrieve(&q.query,q.k.unwrap_or(10));
    Ok(Json(json!({"method":"bm25","hits":hits,"latency_ms":start.elapsed().as_secs_f64()*1000.0})))
}

async fn ask() -> Json<Value> {
    // Fail closed until a real generator and certification adapter are wired.
    Json(json!({"decision":"abstain","reason":"certification_or_generation_unavailable","citations":[]}))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path=env::var("RESEARCH_CORPUS_PATH")?;
    let bind=env::var("RESEARCH_BIND_ADDR")?;
    let papers:Vec<Paper>=serde_json::from_slice(&std::fs::read(path)?)?;
    let count=papers.len();
    let index=Arc::new(Bm25::new(papers).map_err(std::io::Error::other)?);
    let app=Router::new()
        .route("/health",get(move || async move {Json(json!({"status":"ok","documents":count,"generation_enabled":false}))}))
        .route("/search",post(search)).route("/ask",post(ask))
        .layer(DefaultBodyLimit::max(8192)).with_state(index);
    let listener=tokio::net::TcpListener::bind(bind).await?;
    axum::serve(listener,app).await?;
    Ok(())
}
