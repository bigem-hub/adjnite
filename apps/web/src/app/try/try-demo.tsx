"use client";

import { useState } from "react";

type Plan = {
  year_themes?: Array<{ title: string; why_this_fits_you: string; success_metric: string; weekly_time_cost_minutes: number }>;
  quarters?: Array<{ title: string; why_this_fits_you: string; success_metric: string; weekly_time_cost_minutes: number }>;
  weeks?: Array<{ title: string; goal_title: string; why_this_fits_you: string; estimated_minutes: number }>;
  overload_warnings?: string[];
  assumptions?: string[];
};

const API = process.env.NEXT_PUBLIC_ADJNITE_API_URL || "http://localhost:4000";

export function TryDemo() {
  const [about, setAbout] = useState("I want a calmer, healthier year. I can spare about 4 hours a week. I like mornings and walking.");
  const [notes, setNotes] = useState("Journal: I feel better when I sleep before 11.\nHabits: walked twice last week.\nWork: I want to finish my side project.");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [plan, setPlan] = useState<Plan | null>(null);

  async function generate() {
    setLoading(true);
    setError(null);
    setPlan(null);
    try {
      const res = await fetch(`${API}/v1/demo/plan`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ about_you: about, notes }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data?.detail || data?.title || "Request failed");
      setPlan(data.plan as Plan);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : "Something went wrong");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-2">
      <div className="rounded-xl border border-border bg-surface p-6 shadow-card">
        <label className="block text-sm font-medium text-ink" htmlFor="about">About you</label>
        <textarea id="about" value={about} onChange={(e) => setAbout(e.target.value)} rows={5} className="mt-2 w-full rounded-md border border-border bg-bg px-4 py-3 text-ink" />
        <label className="mt-5 block text-sm font-medium text-ink" htmlFor="notes">Notes / journal / habits (optional)</label>
        <textarea id="notes" value={notes} onChange={(e) => setNotes(e.target.value)} rows={7} className="mt-2 w-full rounded-md border border-border bg-bg px-4 py-3 text-ink font-mono text-[0.9rem]" />
        <div className="mt-5 flex flex-wrap items-center gap-3">
          <button onClick={generate} disabled={loading} className="inline-flex min-h-11 items-center rounded-pill bg-accent px-6 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-60">
            {loading ? "Making a plan..." : "Make my plan"}
          </button>
          <p className="text-sm text-ink-muted">Uses the local API at {API}</p>
        </div>
        {error ? <p className="mt-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800">Could not generate a plan: {error}</p> : null}
        <p className="mt-5 text-xs text-ink-faint">Demo only. Nothing is saved. The Groq key stays on the server.</p>
      </div>

      <div className="rounded-xl border border-border bg-bg-subtle p-6 shadow-card min-h-[320px]">
        <p className="text-sm font-medium text-ink-muted">Your draft plan</p>
        {!plan && !loading ? <p className="mt-4 text-ink-muted">Your plan will appear here. Start with the example, then make it yours.</p> : null}
        {loading ? <p className="mt-4 text-ink-muted">Thinking from what you shared…</p> : null}
        {plan ? (
          <div className="mt-4 space-y-6">
            {plan.year_themes?.length ? (
              <div>
                <h2 className="text-sm font-semibold text-ink">Year themes</h2>
                <div className="mt-3 grid gap-3">
                  {plan.year_themes.map((g, i) => (
                    <div key={i} className="rounded-md border border-border bg-surface px-4 py-3">
                      <p className="font-medium text-ink">{g.title}</p>
                      <p className="mt-1 text-sm text-ink-muted">{g.why_this_fits_you}</p>
                      <p className="mt-2 text-xs text-ink-faint">success: {g.success_metric} · {g.weekly_time_cost_minutes} min/week</p>
                    </div>
                  ))}
                </div>
              </div>
            ) : null}
            {plan.weeks?.length ? (
              <div>
                <h2 className="text-sm font-semibold text-ink">This week</h2>
                <ul className="mt-3 space-y-2">
                  {plan.weeks.map((w, i) => (
                    <li key={i} className="rounded-md border border-border bg-surface px-4 py-3">
                      <p className="font-medium text-ink">{w.title}</p>
                      <p className="mt-1 text-sm text-ink-muted">{w.why_this_fits_you}</p>
                      <p className="mt-1 text-xs text-ink-faint">{w.estimated_minutes} min · for: {w.goal_title}</p>
                    </li>
                  ))}
                </ul>
              </div>
            ) : null}
            {plan.assumptions?.length ? (
              <div>
                <h2 className="text-sm font-semibold text-ink">Assumptions</h2>
                <ul className="mt-2 list-disc pl-5 text-sm text-ink-muted space-y-1">
                  {plan.assumptions.map((a, i) => <li key={i}>{a}</li>)}
                </ul>
              </div>
            ) : null}
          </div>
        ) : null}
      </div>
    </div>
  );
}