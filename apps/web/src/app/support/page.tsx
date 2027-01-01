import { PageShell } from "@/components/site-shell";

export default function SupportPage() {
  return (
    <PageShell eyebrow="support" title="need help?" intro="this is a placeholder support page. contact details will be set in docs/PLACEHOLDERS.md.">
      <div className="rounded-lg border border-border bg-surface p-6 shadow-card max-w-reading">
        <h2 className="text-xl font-semibold">before you reach out</h2>
        <ul className="mt-4 space-y-2 text-ink-muted">
          <li>check that your source file uploaded correctly.</li>
          <li>try signing out and back in.</li>
          <li>export your data before deleting an account.</li>
        </ul>
        <p className="mt-6 text-sm text-ink-faint">support email: placeholder (see docs/PLACEHOLDERS.md).</p>
      </div>
    </PageShell>
  );
}
