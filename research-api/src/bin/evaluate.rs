use research_api::{Bm25, Paper, RetrievalPort, metrics};
use serde::Deserialize;
use std::{collections::HashMap, env, time::Instant};

#[derive(Deserialize)]
struct Case { query: String, labels: HashMap<String,u8> }
fn main()->Result<(),Box<dyn std::error::Error>> {
    let corpus:Vec<Paper>=serde_json::from_slice(&std::fs::read(env::var("RESEARCH_CORPUS_PATH")?)?)?;
    let cases:Vec<Case>=serde_json::from_slice(&std::fs::read(env::var("RESEARCH_QRELS_PATH")?)?)?;
    let count=corpus.len();
    let ids:std::collections::HashSet<_>=corpus.iter().map(|p|p.id.clone()).collect();
    if cases.iter().any(|c|c.labels.iter().any(|(id,g)|!ids.contains(id)||*g>3)) {return Err("invalid qrels".into());}
    let index=Bm25::new(corpus).map_err(std::io::Error::other)?;
    let mut results=Vec::new();
    for k in [5,10,20] {
        let (mut r,mut m,mut n,mut valid)=(0.0,0.0,0.0,0usize);
        let mut times=Vec::new();
        for c in &cases {
            let t=Instant::now();
            let ranked=index.retrieve(&c.query,k).into_iter().map(|h|h.paper.id).collect::<Vec<_>>();
            times.push(t.elapsed().as_secs_f64()*1000.0);
            if let Some(v)=metrics(&ranked,&c.labels,k){r+=v.recall;m+=v.mrr;n+=v.ndcg;valid+=1;}
        }
        times.sort_by(f64::total_cmp);
        let pct=|p:f64| if times.is_empty(){None}else{Some(times[((p*times.len() as f64).ceil() as usize).max(1)-1])};
        let avg=|x:f64| if valid==0{None}else{Some(x/valid as f64)};
        results.push(serde_json::json!({"k":k,"recall":avg(r),"mrr":avg(m),"ndcg":avg(n),"ranked_cases":valid,"excluded_no_relevant":cases.len()-valid,"p50_ms":pct(0.5),"p95_ms":pct(0.95),"p99_ms":pct(0.99)}));
    }
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({"method":"bm25","documents":count,"queries":cases.len(),"metrics":results}))?);
    Ok(())
}
