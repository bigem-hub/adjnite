import { PageShell } from "@/components/site-shell";

export default function TermsPage() {
  return (
    <PageShell eyebrow="legal" title="terms of service" intro="placeholder. final terms will be reviewed before launch.">
      <div className="max-w-reading space-y-4 text-ink-muted">
        <p>by using this service, you agree to use it lawfully and responsibly.</p>
        <p>the service provides planning suggestions, not professional medical, legal, or financial advice.</p>
        <p>this placeholder is not a final terms document.</p>
      </div>
    </PageShell>
  );
}

