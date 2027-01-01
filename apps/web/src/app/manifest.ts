import type { MetadataRoute } from "next";

export default function manifest(): MetadataRoute.Manifest {
  return {
    name: "adjnite",
    short_name: "adjnite",
    description: "a personal goal engine, made from your life.",
    start_url: "/",
    display: "standalone",
    background_color: "#FBF8F3",
    theme_color: "#D95C3B",
    icons: [
      { src: "/brand/favicon.svg", sizes: "any", type: "image/svg+xml", purpose: "any" },
      { src: "/brand/adjnite-icon-light.svg", sizes: "256x256", type: "image/svg+xml", purpose: "maskable" }
    ],
  };
}
