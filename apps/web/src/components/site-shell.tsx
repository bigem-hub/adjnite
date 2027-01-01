import Image from "next/image";
import Link from "next/link";

const nav = [
  { href: "/about", label: "About" },
  { href: "/blog", label: "Blog" },
  { href: "/pricing", label: "Pricing" },
];

export function SiteHeader() {
  return (
    <header className="mx-auto flex w-full max-w-content items-center justify-between px-6 py-6 md:px-10">
      <Link href="/" aria-label="adjnite home" className="flex items-center gap-3">
        <Image src="/brand/adjnite-wordmark-light.svg" alt="adjnite" width={150} height={34} priority />
      </Link>
      <nav aria-label="Primary" className="hidden items-center gap-8 text-sm text-ink-muted md:flex">
        {nav.map((item) => (
          <Link key={item.href} className="hover:text-ink" href={item.href}>
            {item.label}
          </Link>
        ))}
        <Link className="hover:text-ink" href="/signin">
          Sign in
        </Link>
        <Link
          className="inline-flex min-h-11 items-center rounded-pill bg-accent px-5 font-medium text-accent-ink hover:bg-accent-hover"
          href="/try"
        >
          Try for free
        </Link>
      </nav>
      <Link
        className="inline-flex min-h-11 items-center rounded-pill bg-accent px-5 text-sm font-medium text-accent-ink md:hidden"
        href="/try"
      >
        Try for free
      </Link>
    </header>
  );
}

export function SiteFooter() {
  return (
    <footer className="border-t border-border px-6 py-10 text-sm text-ink-muted md:px-10">
      <div className="mx-auto grid w-full max-w-content gap-8 md:grid-cols-4">
        <div>
          <Image src="/brand/adjnite-wordmark-light.svg" alt="adjnite" width={132} height={30} />
          <p className="mt-4 max-w-[28ch]">a personal goal engine, made from your life.</p>
        </div>
        <div>
          <p className="font-medium text-ink">product</p>
          <ul className="mt-3 space-y-2">
            <li><Link className="hover:text-ink" href="/features">Features</Link></li>
            <li><Link className="hover:text-ink" href="/pricing">Pricing</Link></li>
            <li><Link className="hover:text-ink" href="/support">Support</Link></li>
          </ul>
        </div>
        <div>
          <p className="font-medium text-ink">company</p>
          <ul className="mt-3 space-y-2">
            <li><Link className="hover:text-ink" href="/about">About</Link></li>
            <li><Link className="hover:text-ink" href="/blog">Blog</Link></li>
          </ul>
        </div>
        <div>
          <p className="font-medium text-ink">legal</p>
          <ul className="mt-3 space-y-2">
            <li><Link className="hover:text-ink" href="/terms">Terms</Link></li>
            <li><Link className="hover:text-ink" href="/privacy">Privacy</Link></li>
            <li><Link className="hover:text-ink" href="/cookies">Cookies</Link></li>
          </ul>
        </div>
      </div>
      <div className="mx-auto mt-10 flex w-full max-w-content flex-col gap-2 border-t border-border pt-6 md:flex-row md:items-center md:justify-between">
        <p>© 2027 adjnite. All rights reserved.</p>
        <p>contact details: see docs/PLACEHOLDERS.md (placeholder).</p>
      </div>
    </footer>
  );
}

export function PageShell({
  eyebrow,
  title,
  intro,
  children,
}: {
  eyebrow?: string;
  title: string;
  intro?: string;
  children?: React.ReactNode;
}) {
  return (
    <main id="main" className="min-h-screen bg-bg text-ink">
      <SiteHeader />
      <section className="mx-auto w-full max-w-content px-6 pb-20 pt-10 md:px-10 md:pb-28 md:pt-16">
        {eyebrow ? <p className="mb-4 text-sm font-medium text-ink-muted">{eyebrow}</p> : null}
        <h1 className="max-w-[900px] font-display text-[clamp(2.25rem,4.8vw,3.5rem)] leading-[1.06] tracking-[-0.02em]">
          {title}
        </h1>
        {intro ? <p className="mt-6 max-w-measure text-[1.125rem] leading-[1.7] text-ink-muted">{intro}</p> : null}
        {children ? <div className="mt-10">{children}</div> : null}
      </section>
      <SiteFooter />
    </main>
  );
}
