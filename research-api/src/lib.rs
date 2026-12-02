use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Paper {
    pub id: String,
    pub title: String,
    pub abstract_text: String,
    pub source_url: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Hit {
    pub paper: Paper,
    pub score: f64,
}

pub trait RetrievalPort: Send + Sync {
    fn retrieve(&self, query: &str, k: usize) -> Vec<Hit>;
}

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty()).map(str::to_lowercase).collect()
}

pub struct Bm25 {
    papers: Vec<Paper>,
    terms: Vec<HashMap<String, usize>>,
    lengths: Vec<usize>,
    df: HashMap<String, usize>,
    avg: f64,
}

impl Bm25 {
    pub fn new(papers: Vec<Paper>) -> Result<Self, &'static str> {
        let mut ids = HashSet::new();
        if papers.iter().any(|p| p.id.trim().is_empty() || !ids.insert(p.id.clone()) ||
            !(p.source_url.starts_with("https://") || p.source_url.starts_with("http://"))) {
            return Err("invalid or duplicate paper id/source");
        }
        let mut terms = Vec::new();
        let mut lengths = Vec::new();
        let mut df = HashMap::new();
        for p in &papers {
            let ts = tokens(&format!("{} {} {}", p.title, p.abstract_text, p.tags.join(" ")));
            lengths.push(ts.len());
            let mut counts = HashMap::new();
            for t in ts { *counts.entry(t).or_insert(0) += 1; }
            for t in counts.keys() { *df.entry(t.clone()).or_insert(0) += 1; }
            terms.push(counts);
        }
        let avg = (lengths.iter().sum::<usize>() as f64 / papers.len().max(1) as f64).max(1.0);
        Ok(Self { papers, terms, lengths, df, avg })
    }
}
impl RetrievalPort for Bm25 {
    fn retrieve(&self, query: &str, k: usize) -> Vec<Hit> {
        let q: HashSet<_> = tokens(query).into_iter().collect();
        let mut q: Vec<_> = q.into_iter().collect();
        q.sort();
        let n = self.papers.len() as f64;
        let mut hits = Vec::new();
        for (i, p) in self.papers.iter().enumerate() {
            let mut score = 0.0;
            for t in &q {
                let tf = *self.terms[i].get(t).unwrap_or(&0) as f64;
                let df = *self.df.get(t).unwrap_or(&0) as f64;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                score += idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * self.lengths[i] as f64 / self.avg));
            }
            if score > 0.0 { hits.push(Hit { paper: p.clone(), score }); }
        }
        hits.sort_by(|a,b| b.score.total_cmp(&a.score).then_with(|| a.paper.id.cmp(&b.paper.id)));
        hits.truncate(k);
        hits
    }
}

// Rank fusion consumes independent ranked lists. It does not imply a dense
// model is configured; a dense adapter must provide a real second ranking.
pub fn rrf(lists: &[Vec<Hit>], k: usize) -> Vec<Hit> {
    let mut fused: HashMap<String, Hit> = HashMap::new();
    for list in lists {
        let mut seen = HashSet::new();
        for (i,h) in list.iter().enumerate() {
            if !seen.insert(&h.paper.id) { continue; }
            let entry = fused.entry(h.paper.id.clone()).or_insert_with(|| Hit { paper: h.paper.clone(), score: 0.0 });
            entry.score += 1.0 / (61.0 + i as f64);
        }
    }
    let mut out: Vec<_> = fused.into_values().collect();
    out.sort_by(|a,b| b.score.total_cmp(&a.score).then_with(|| a.paper.id.cmp(&b.paper.id)));
    out.truncate(k);
    out
}

#[derive(Debug, Serialize)]
pub struct Metrics { pub recall: f64, pub mrr: f64, pub ndcg: f64 }
pub fn metrics(ranked: &[String], labels: &HashMap<String,u8>, k: usize) -> Option<Metrics> {
    let relevant = labels.values().filter(|&&v| v > 0).count();
    if relevant == 0 || k == 0 { return None; }
    let mut seen = HashSet::new();
    let (mut found, mut mrr, mut dcg) = (0, 0.0, 0.0);
    for (i,id) in ranked.iter().take(k).enumerate() {
        let grade = if seen.insert(id) { *labels.get(id).unwrap_or(&0) } else { 0 };
        if grade > 0 { found += 1; if mrr == 0.0 { mrr = 1.0 / (i+1) as f64; } }
        dcg += (2_f64.powi(grade as i32)-1.0) / ((i+2) as f64).log2();
    }
    let mut ideal: Vec<_> = labels.values().copied().collect();
    ideal.sort_unstable_by(|a,b| b.cmp(a));
    let idcg: f64 = ideal.iter().take(k).enumerate().map(|(i,g)| (2_f64.powi(*g as i32)-1.0)/((i+2) as f64).log2()).sum();
    Some(Metrics { recall: found as f64 / relevant as f64, mrr, ndcg: dcg/idcg })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(id:&str, title:&str)->Paper { Paper{id:id.into(),title:title.into(),abstract_text:String::new(),source_url:"https://example.invalid/paper".into(),tags:vec![]} }
    #[test] fn lexical_and_empty() {
        let index = Bm25::new(vec![p("a","flood risk"),p("b","neural ranking")]).unwrap();
        assert_eq!(index.retrieve("ranking",10)[0].paper.id,"b");
        assert!(index.retrieve("unmatched",10).is_empty());
    }
    #[test] fn duplicate_ids_rejected(){ assert!(Bm25::new(vec![p("a","one"),p("a","two")]).is_err()); }
    #[test] fn fusion_and_metrics(){
        let a=Hit{paper:p("a","one"),score:1.0};
        let b=Hit{paper:p("b","two"),score:1.0};
        let h=rrf(&[vec![a.clone(),b.clone()],vec![b]],2);
        assert_eq!(h[0].paper.id,"b");
        let labels=HashMap::from([("a".into(),1),("b".into(),3)]);
        let m=metrics(&["b".into(),"a".into()],&labels,2).unwrap();
        assert_eq!(m.recall,1.0); assert_eq!(m.mrr,1.0); assert!((m.ndcg-1.0).abs()<1e-12);
        assert!(metrics(&[],&HashMap::new(),10).is_none());
        assert_eq!(metrics(&["a".into(),"a".into()],&labels,2).unwrap().recall,0.5);
    }
}
