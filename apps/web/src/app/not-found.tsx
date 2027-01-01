import Link from "next/link";
import { SiteFooter, SiteHeader } from "@/components/site-shell";

export default function NotFound() {
  return (
    <main id="main" className="min-h-screen bg-bg text-ink">
      <SiteHeader />
      <section className="mx-auto w-full max-w-content px-6 py-24 md:px-10">
        <p className="text-sm font-medium text-ink-muted">404</p>
        <h1 className="mt-4 font-display text-[clamp(2.2rem,5vw,3.8rem)] leading-[1.05] tracking-[-0.02em]">this page isn’t here.</h1>
        <p className="mt-5 max-w-measure text-ink-muted">the link may be old, or the page may have moved.</p>
        <Link className="mt-8 inline-flex min-h-11 items-center rounded-pill bg-accent px-6 font-medium text-accent-ink hover:bg-accent-hover" href="/">Go home</Link>
      </section>
      <SiteFooter />
    </main>
  );
}
