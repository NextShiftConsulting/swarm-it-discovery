import React, { useState } from "react";
import Layout from "../components/Layout";

type Hit = { paper: { id: string; title: string; abstract_text: string; source_url: string }; score: number };
type Result = { method: string; hits: Hit[]; latency_ms: number };
const ResearchPage: React.FC = () => {
  const [query, setQuery] = useState("");
  const [result, setResult] = useState<Result | null>(null);
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const submit = async (mode: "search" | "ask") => {
    setBusy(true); setMessage(""); setResult(null);
    try {
      const base = process.env.GATSBY_RESEARCH_API_BASE;
      if (!base) throw new Error("Research service is not configured.");
      const url = new URL(base, window.location.origin);
      if (url.origin !== window.location.origin || url.search || url.hash) throw new Error("Invalid research service configuration.");
      url.pathname = url.pathname.replace(/\/$/, "") + "/" + mode;
      const response = await fetch(url.toString(), {method:"POST", headers:{"Content-Type":"application/json"}, body:JSON.stringify({query,k:10}), signal:AbortSignal.timeout(15000)});
      if (!response.ok) throw new Error("Research service unavailable.");
      const data = await response.json();
      if (mode === "search") {
        if (!Array.isArray(data.hits)) throw new Error("Unexpected search response.");
        setResult(data as Result);
      } else {
        setMessage(data.decision === "abstain" ? "The system declined to answer: certified generation is unavailable." : "Unexpected answer response.");
      }
    } catch (e) { setMessage(e instanceof Error ? e.message : "Research service unavailable."); }
    finally { setBusy(false); }
  };
  return <Layout pageTitle="Research search">
    <section className="max-w-4xl mx-auto px-4 py-8">
      <p className="mb-4">Experimental BM25 search. Certified answers remain disabled until validated.</p>
      <form onSubmit={e => {e.preventDefault(); void submit("search");}}>
        <label htmlFor="research-query">Research question or keywords</label>
        <input id="research-query" className="block w-full border rounded p-3 my-3 text-gray-900" value={query} maxLength={512} onChange={e=>setQuery(e.target.value)} required />
        <button className="bg-blue-700 text-white rounded px-4 py-2 mr-2" disabled={busy || !query.trim()} type="submit">Search</button>
        <button className="border rounded px-4 py-2" disabled={busy || !query.trim()} type="button" onClick={()=>void submit("ask")}>Ask research</button>
      </form>
      <div aria-live="polite" className="my-4">{busy ? "Searching…" : message}</div>
      {result && <><p>{result.method} · {result.hits.length} results · {result.latency_ms.toFixed(1)} ms server retrieval</p>
      {result.hits.map(h=><article key={h.paper.id} className="border rounded p-4 my-3"><h2 className="font-bold">{h.paper.title}</h2><p>{h.paper.abstract_text}</p>{/^https?:\/\//i.test(h.paper.source_url) && <a href={h.paper.source_url} className="underline" rel="noreferrer" target="_blank">Source paper</a>}</article>)}</>}
    </section>
  </Layout>;
};
export default ResearchPage;
