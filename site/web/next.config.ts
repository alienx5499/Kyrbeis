import { ZONE_PATHS } from "@kyrbeis/console-kit/zones";
import type { NextConfig } from "next";

const origin = (url: string) => url.trim().replace(/\/+$/, "");

const config: NextConfig = {
  images: { qualities: [75, 95] },
  transpilePackages: ["@kyrbeis/console-kit", "@kyrbeis/hash"],
  experimental: { optimizePackageImports: ["@kyrbeis/console-kit"] },
  // Public images have no hash in their names, so they get a day plus a week of revalidation.
  // Hashed /_next assets keep Next's own immutable header.
  async headers() {
    const cache = [
      { key: "Cache-Control", value: "public, max-age=86400, stale-while-revalidate=604800" },
    ];
    return ["/art/:path*", "/logo/:path*", "/header-mark.png", "/header-mark-ink.png"].map(
      (source) => ({ source, headers: cache }),
    );
  },
  // The Site is the one public address (H13.1). Each Zone serves its pages, its /_next assets
  // and its images under its own basePath, so these two rewrites carry them too.
  async rewrites() {
    const witness = process.env.NEXT_PUBLIC_AGENT_WITNESS_URL || "http://localhost:3001";
    const invoices = process.env.NEXT_PUBLIC_INVOICE_TRAIL_URL || "http://localhost:3002";
    // The bare root gets its own rule: ":path*" would send "/witness/", which the zone
    // redirects back to "/witness", looping through this rewrite forever.
    return (
      [
        [ZONE_PATHS.witness, origin(witness)],
        [ZONE_PATHS.invoices, origin(invoices)],
      ] as const
    ).flatMap(([base, to]) => [
      { source: base, destination: `${to}${base}` },
      { source: `${base}/:path+`, destination: `${to}${base}/:path+` },
    ]);
  },
  // Sources import with ".js" specifiers (NodeNext style) that point at ".ts"/".tsx" files.
  webpack(webpackConfig) {
    webpackConfig.resolve.extensionAlias = {
      ".js": [".ts", ".tsx", ".js"],
    };
    return webpackConfig;
  },
};

export default config;
