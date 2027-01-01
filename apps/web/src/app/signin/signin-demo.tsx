"use client";

import Link from "next/link";
import { useEffect, useState } from "react";

const API = process.env.NEXT_PUBLIC_ADJNITE_API_URL || "http://localhost:4000";

type Meta = { name: string; env: string; groq_configured: boolean; mode: string; note: string };

export function SignInDemo() {
  const [meta, setMeta] = useState<Meta | null>(null);
  const [err, setErr] = useState<string | null>(null);

  useEffect(() => {
    fetch(`${API}/v1/meta`)
      .then((r) => r.json())
      .then(setMeta)
      .catch((e) => setErr(e.message));
  }, []);

  return (
    <div className="max-w-[560px] rounded-xl border border-border bg-surface p-6 shadow-card">
      <label className="block text-sm font-medium text-ink" htmlFor="email">email</label>
      <input id="email" type="email" disabled placeholder="you@example.com" className="mt-2 min-h-12 w-full rounded-md border border-border bg-bg px-4 text-ink" />
      <button disabled className="mt-5 inline-flex min-h-11 w-full items-center justify-center rounded-pill bg-accent px-6 font-medium text-accent-ink opacity-70">Continue (account auth coming in Phase 1)</button>
      <p className="mt-4 text-sm text-ink-muted">no account? <Link className="underline" href="/try">try adjnite</Link></p>

      <div className="mt-8 rounded-lg border border-border bg-bg-subtle p-4">
        <p className="text-sm font-medium text-ink">Local API status</p>
        {err ? <p className="mt-2 text-sm text-danger">Could not reach API at {API}: {err}</p> : null}
        {meta ? (
          <ul className="mt-2 space-y-1 text-sm text-ink-muted">
            <li><span className="text-ink-faint">api:</span> {meta.name} ({meta.env})</li>
            <li><span className="text-ink-faint">mode:</span> {meta.mode}</li>
            <li><span className="text-ink-faint">groq configured:</span> {meta.groq_configured ? "yes (server-side)" : "no"}</li>
            <li className="text-ink-faint">{meta.note}</li>
          </ul>
        ) : !err ? <p className="mt-2 text-sm text-ink-muted">Checking {API}?</p> : null}
      </div>
    </div>
  );
}
