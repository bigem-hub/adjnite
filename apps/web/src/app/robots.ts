import type { MetadataRoute } from "next";

export default function robots(): MetadataRoute.Robots {
  const base = "https://placeholder.invalid"; // see docs/PLACEHOLDERS.md
  return {
    rules: { userAgent: "*", allow: "/" },
    sitemap: `${base}/sitemap.xml`,
  };
}
