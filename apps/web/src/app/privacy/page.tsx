import { PageShell } from "@/components/site-shell";

export default function PrivacyPage() {
  return (
    <PageShell eyebrow="legal" title="privacy policy" intro="placeholder. final policy will be reviewed before launch.">
      <div className="prose-like max-w-reading space-y-4 text-ink-muted">
        <p>the product is designed to be clear about data. you choose what sources to connect. you can export your data and delete your account.</p>
        <p>AI processing: Groq is used server-side only. controls for what goes to the AI will be visible in settings.</p>
        <p>this placeholder is not legal advice and not a final privacy policy.</p>
      </div>
    </PageShell>
  );
}

