import { PageShell } from "@/components/site-shell";
import { TryDemo } from "./try-demo";

export default function TryPage() {
  return (
    <PageShell
      eyebrow="get started"
      title="try adjnite"
      intro="Give adjnite a little context. It will draft a small, realistic plan you can adjust. This demo uses the local API and your server-side Groq key; no data is stored."
    >
      <TryDemo />
    </PageShell>
  );
}
