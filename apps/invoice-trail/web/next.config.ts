import type { NextConfig } from "next";

const config: NextConfig = {
  basePath: "/invoices",
  images: { qualities: [75, 95] },
  transpilePackages: ["@kyrbeis/console-kit", "@kyrbeis/hash"],
  // Rewrites barrel imports to direct modules so server files do not pull in hook-using client components.
  experimental: { optimizePackageImports: ["@kyrbeis/console-kit"] },
  // Sources import with ".js" specifiers (NodeNext style) that point at ".ts"/".tsx" files.
  webpack(webpackConfig) {
    webpackConfig.resolve.extensionAlias = {
      ".js": [".ts", ".tsx", ".js"],
    };
    return webpackConfig;
  },
};

export default config;
