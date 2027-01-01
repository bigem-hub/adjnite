import { PageShell } from "@/components/site-shell";

export default function CookiesPage() {
  return (
    <PageShell eyebrow="legal" title="cookie policy" intro="placeholder. cookie consent banner and final policy will be added in Phase 1.">
      <div className="max-w-reading space-y-4 text-ink-muted">
        <p>only the cookies needed for sign-in and preferences, plus any optional analytics you agree to.</p>
        <p>this placeholder is not a final cookie policy.</p>
      </div>
    </PageShell>
  );
}

