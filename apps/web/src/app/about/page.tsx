import { PageShell } from "@/components/site-shell";

export default function AboutPage() {
  return (
    <PageShell
      eyebrow="about"
      title="built for people who want a calmer year."
      intro="a personal goal engine called adjnite learns from what you give it — notes, a journal, habits, a calendar — then helps you set, schedule, and adapt goals that fit real life."
    >
      <div className="grid gap-6 md:grid-cols-2">
        <div className="rounded-lg border border-border bg-surface p-6 shadow-card">
          <h2 className="text-xl font-semibold tracking-[-0.01em]">why it exists</h2>
          <p className="mt-3 text-ink-muted">most plans fail because they start from a blank page. starting from your life makes the next step feel possible.</p>
        </div>
        <div className="rounded-lg border border-border bg-surface p-6 shadow-card">
          <h2 className="text-xl font-semibold tracking-[-0.01em]">how it treats your data</h2>
          <p className="mt-3 text-ink-muted">you choose what to connect. you can see what goes to the AI, export your data, and delete your account.</p>
        </div>
      </div>
    </PageShell>
  );
}

