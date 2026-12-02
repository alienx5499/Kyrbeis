import type { NextConfig } from "next";
// No ".js" here: Next loads this config with plain require, which does not map ".js" to ".ts".
import { BASE_PATH } from "./src/lib/basePath";

const config: NextConfig = {
  basePath: BASE_PATH,
  // The largest plate shows near 1000 px wide, so 3840 is never needed; made images are kept 31 days so Vercel does not remake them.
  images: {
    qualities: [75, 95],
    deviceSizes: [640, 750, 828, 1080, 1200, 1920, 2048],
    minimumCacheTTL: 2678400,
  },
  transpilePackages: ["@kyrbeis/console-kit", "@kyrbeis/hash"],
  // Rewrites barrel imports to direct modules so server files do not pull in hook-using client components.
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
  // Sources import with ".js" specifiers (NodeNext style) that point at ".ts"/".tsx" files.
  webpack(webpackConfig) {
    webpackConfig.resolve.extensionAlias = {
      ".js": [".ts", ".tsx", ".js"],
    };
    return webpackConfig;
  },
};

export default config;
