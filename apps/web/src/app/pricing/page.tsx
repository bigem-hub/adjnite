import Link from "next/link";
import { PageShell } from "@/components/site-shell";

export default function PricingPage() {
  return (
    <PageShell
      eyebrow="pricing"
      title="simple plans."
      intro="start free. upgrade when you want more room."
    >
      <div className="grid gap-6 md:grid-cols-2">
        <div className="rounded-xl border border-border bg-surface p-7 shadow-card">
          <p className="text-sm font-medium text-ink-muted">Free</p>
          <p className="mt-3 font-display text-4xl tracking-[-0.02em]">$0</p>
          <p className="mt-3 text-ink-muted">for getting started and building a real plan.</p>
          <ul className="mt-6 space-y-3 text-sm text-ink-muted">
            <li>connect a few sources</li>
            <li>set goals for the year</li>
            <li>weekly check-ins</li>
          </ul>
          <Link className="mt-8 inline-flex min-h-11 items-center rounded-pill border border-border-strong px-6 font-medium" href="/try">Start free</Link>
        </div>
        <div className="rounded-xl border border-border-strong bg-surface p-7 shadow-card">
          <p className="text-sm font-medium text-accent">Pro (placeholder)</p>
          <p className="mt-3 font-display text-4xl tracking-[-0.02em]">TBD</p>
          <p className="mt-3 text-ink-muted">for deeper briefings, recaps, and more history.</p>
          <ul className="mt-6 space-y-3 text-sm text-ink-muted">
            <li>everything in Free</li>
            <li>audio briefings and recaps</li>
            <li>more sources and usage</li>
          </ul>
          <Link className="mt-8 inline-flex min-h-11 items-center rounded-pill bg-accent px-6 font-medium text-accent-ink hover:bg-accent-hover" href="/try">Try for free</Link>
        </div>
      </div>
      <p className="mt-6 text-sm text-ink-faint">pricing is a placeholder until product/Pane 1 confirm plans. no charges are configured in this repo.</p>
    </PageShell>
  );
}
