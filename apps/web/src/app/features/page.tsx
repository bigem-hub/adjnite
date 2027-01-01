import { PageShell } from "@/components/site-shell";

const items = [
  ["Ask with citations", "answers point back to the exact note or entry they came from."],
  ["Audio briefing", "a short briefing you can listen to, with a transcript."],
  ["Check-ins", "quick check-ins that keep the plan honest."],
  ["Voice check-in", "say how it went. see the words as you speak."],
  ["Goals that break down", "year to quarter to week to today, with clear progress."],
  ["Recaps", "a look back at what moved, with slides you can export."],
];

export default function FeaturesPage() {
  return (
    <PageShell eyebrow="features" title="tools that work together." intro="every part of adjnite is built around one thing: turning what you already have into a plan you can follow.">
      <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
        {items.map(([title, text]) => (
          <article key={title} className="rounded-lg border border-border bg-surface p-6 shadow-card">
            <h2 className="text-[1.15rem] font-semibold tracking-[-0.01em]">{title}</h2>
            <p className="mt-3 text-ink-muted">{text}</p>
          </article>
        ))}
      </div>
    </PageShell>
  );
}
