import type { MetadataRoute } from "next";

export default function sitemap(): MetadataRoute.Sitemap {
  const base = "https://placeholder.invalid"; // see docs/PLACEHOLDERS.md
  const routes = ["", "/features", "/about", "/blog", "/pricing", "/support", "/privacy", "/terms", "/cookies"];
  return routes.map((route) => ({ url: `${base}${route}`, lastModified: new Date("2027-01-01") }));
}
