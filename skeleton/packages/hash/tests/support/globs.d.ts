// The package tsconfig has `types: []`, so Vite's `import.meta.glob` is declared here
// for the one form the source-scan test uses.
interface ImportMeta {
  glob(
    pattern: string,
    options: { query: "?raw"; import: "default"; eager: true },
  ): Record<string, string>;
}
