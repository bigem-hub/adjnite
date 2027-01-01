import { PageShell } from "@/components/site-shell";

const posts = [
  { title: "how to set goals that fit your life", date: "2027-01-01", summary: "a simple way to start from what you already do." },
  { title: "what a weekly review should answer", date: "2027-01-01", summary: "three questions that keep a plan useful." },
  { title: "notes are enough to begin", date: "2027-01-01", summary: "you do not need a perfect system to start." },
];

export default function BlogPage() {
  return (
    <PageShell eyebrow="blog" title="notes on planning well." intro="short, practical writing about goals, habits, and reviews.">
      <div className="grid gap-5">
        {posts.map((post) => (
          <article key={post.title} className="rounded-lg border border-border bg-surface p-6 shadow-card">
            <p className="text-xs text-ink-faint">{post.date}</p>
            <h2 className="mt-2 text-xl font-semibold tracking-[-0.01em]">{post.title}</h2>
            <p className="mt-2 text-ink-muted">{post.summary}</p>
            <p className="mt-4 text-sm text-ink-faint">MDX post placeholder (Phase 1).</p>
          </article>
        ))}
      </div>
    </PageShell>
  );
}
