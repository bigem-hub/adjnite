import Link from "next/link";
import { SiteFooter, SiteHeader } from "@/components/site-shell";

const sources = ["my notes", "journal.txt", "habits.csv", "calendar.ics"];

const goals = [
  { label: "Run 3 mornings a week", note: "from: journal + habits" },
  { label: "Ship the side project", note: "from: notes" },
  { label: "Save a little every month", note: "from: calendar + notes" },
];

const features = [
  { title: "Ask with citations", text: "Ask questions and see the exact note or entry behind each answer." },
  { title: "A plan that adjusts", text: "Goals break into quarters, weeks, and today. Plans shift when life does." },
  { title: "Check-ins that stick", text: "Quick check-ins, a weekly review, and a clear next step." },
];

export default function Home() {
  return (
    <main id="main" className="min-h-screen bg-bg text-ink">
      <SiteHeader />

      <section className="mx-auto grid w-full max-w-content gap-12 px-6 pb-20 pt-10 md:grid-cols-2 md:items-end md:px-10 md:pb-28 md:pt-16">
        <div className="max-w-[640px]">
          <p className="mb-5 text-sm font-medium tracking-[0.01em] text-ink-muted">
            a personal goal engine for 2027
          </p>
          <h1 className="font-display text-[clamp(2.75rem,6vw,4.5rem)] leading-[1.02] tracking-[-0.03em] text-ink">
            everything for your year, made from your life.
          </h1>
          <p className="mt-6 max-w-measure text-[1.125rem] leading-[1.7] text-ink-muted">
            adjnite learns from the notes, journal entries, habits, and plans you
            already have. then it helps you set, schedule, and adjust goals that
            actually fit.
          </p>
          <div className="mt-8 flex flex-wrap items-center gap-4">
            <Link className="inline-flex min-h-11 items-center rounded-pill bg-accent px-6 font-medium text-accent-ink hover:bg-accent-hover" href="/try">
              Try for free
            </Link>
            <Link className="inline-flex min-h-11 items-center rounded-pill border border-border-strong px-6 font-medium text-ink hover:bg-surface" href="/features">
              See how it works
            </Link>
          </div>
          <ul className="mt-8 flex flex-wrap gap-x-6 gap-y-2 text-sm text-ink-muted" aria-label="Highlights">
            <li>private by default</li>
            <li>built around your sources</li>
            <li>plans that adjust</li>
          </ul>
        </div>

        <div className="rounded-xl border border-border bg-surface p-6 shadow-card md:p-8">
          <div className="mb-6 flex items-center justify-between gap-4">
            <p className="text-sm font-medium text-ink-muted">Made from</p>
            <span className="rounded-pill bg-accent-soft px-3 py-1 text-xs font-medium text-ink">
              your sources
            </span>
          </div>
          <div className="space-y-3" aria-label="Example sources">
            {sources.map((source, i) => (
              <div
                key={source}
                className={`flex items-center justify-between rounded-md border px-4 py-3 ${i === 0 ? "border-border-strong bg-bg-subtle" : "border-border bg-surface"}`}
              >
                <span className="font-mono text-[0.86rem] text-ink">{source}</span>
                <span className="text-xs text-ink-faint">read</span>
              </div>
            ))}
          </div>
          <div className="my-6 flex items-center gap-3 text-sm text-ink-muted">
            <span className="h-px flex-1 bg-border" aria-hidden="true" />
            <span>becomes</span>
            <span className="h-px flex-1 bg-border" aria-hidden="true" />
          </div>
          <div className="grid gap-3" aria-label="Example goals">
            {goals.map((goal) => (
              <article key={goal.label} className="rounded-md border border-border bg-bg-subtle px-4 py-4">
                <p className="font-medium leading-snug text-ink">{goal.label}</p>
                <p className="mt-2 text-xs text-ink-faint">{goal.note}</p>
              </article>
            ))}
          </div>
        </div>
      </section>

      <section className="border-y border-border bg-bg-subtle">
        <div className="mx-auto w-full max-w-content px-6 py-20 md:px-10 md:py-24">
          <div className="grid gap-10 md:grid-cols-[1.1fr_0.9fr] md:items-end">
            <div>
              <p className="mb-4 text-sm font-medium text-ink-muted">the idea</p>
              <h2 className="max-w-[760px] font-display text-[clamp(1.75rem,3.2vw,2.5rem)] leading-[1.12] tracking-[-0.015em]">
                your whole year, in one place.
              </h2>
            </div>
            <p className="max-w-measure text-ink-muted">
              a few small tools, working from the same sources. no blank-page planning.
            </p>
          </div>
          <div className="mt-10 grid gap-6 md:grid-cols-2">
            <article className="rounded-xl border border-border bg-surface p-7 shadow-card md:row-span-2">
              <p className="text-sm font-medium text-ink-muted">01</p>
              <h3 className="mt-4 font-display text-[2rem] leading-[1.1] tracking-[-0.02em] text-ink">{features[0].title}</h3>
              <p className="mt-4 max-w-measure text-[1rem] leading-[1.75] text-ink-muted">{features[0].text}</p>
              <div className="mt-8 rounded-lg border border-border bg-bg-subtle p-4">
                <p className="text-xs text-ink-faint">example citation</p>
                <p className="mt-2 text-sm text-ink">“you wrote that mornings feel easiest before work.”</p>
                <p className="mt-3 inline-flex rounded-pill bg-accent-soft px-3 py-1 text-xs text-ink">source: journal.txt</p>
              </div>
            </article>
            {features.slice(1).map((feature, index) => (
              <article key={feature.title} className="rounded-lg border border-border bg-surface p-6 shadow-card">
                <p className="text-sm font-medium text-ink-muted">0{index + 2}</p>
                <h3 className="mt-3 text-[1.2rem] font-semibold tracking-[-0.01em] text-ink">{feature.title}</h3>
                <p className="mt-3 text-[0.98rem] leading-[1.7] text-ink-muted">{feature.text}</p>
              </article>
            ))}
          </div>
        </div>
      </section>

      <section className="mx-auto w-full max-w-content px-6 py-20 md:px-10 md:py-24">
        <div className="max-w-[760px]">
          <p className="mb-4 text-sm font-medium text-ink-muted">in your pocket</p>
          <h2 className="font-display text-[clamp(1.75rem,3.2vw,2.5rem)] leading-[1.12] tracking-[-0.015em]">
            the same plan, wherever you are.
          </h2>
          <p className="mt-5 max-w-measure text-ink-muted">
            the web app and Android app share the same plan. check in, listen to a briefing, or see today&rsquo;s next step on the go.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <span className="inline-flex min-h-11 items-center rounded-pill border border-border px-5 text-sm text-ink-muted">App Store (placeholder)</span>
            <span className="inline-flex min-h-11 items-center rounded-pill border border-border px-5 text-sm text-ink-muted">Google Play (placeholder)</span>
          </div>
        </div>
      </section>

      <section className="border-t border-border bg-bg-subtle">
        <div className="mx-auto flex w-full max-w-content flex-col items-start justify-between gap-6 px-6 py-16 md:flex-row md:items-center md:px-10">
          <div>
            <h2 className="font-display text-[2rem] leading-[1.1] tracking-[-0.02em]">ready when you are.</h2>
            <p className="mt-3 text-ink-muted">start with what you already have. let adjnite do the sorting.</p>
          </div>
          <Link className="inline-flex min-h-11 items-center rounded-pill bg-accent px-6 font-medium text-accent-ink hover:bg-accent-hover" href="/try">
            Try for free
          </Link>
        </div>
      </section>

      <SiteFooter />
    </main>
  );
}

