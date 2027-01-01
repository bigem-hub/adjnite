import { PageShell } from "@/components/site-shell";
import { SignInDemo } from "./signin-demo";

export default function SignInPage() {
  return (
    <PageShell
      eyebrow="account"
      title="sign in"
      intro="Account sign-in will use the adjnite API (email/passkey). For now, you can check the local API connection here."
    >
      <SignInDemo />
    </PageShell>
  );
}
