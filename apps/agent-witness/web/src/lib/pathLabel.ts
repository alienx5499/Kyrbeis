export type PathKind = "path" | "none" | "outside" | "redacted";
export type PathTone = "default" | "ink-soft" | "blue";

export function pathLabel(kind: PathKind, path?: string): { text: string; tone: PathTone } {
  switch (kind) {
    case "none":
      return { text: "no file", tone: "ink-soft" };
    case "outside":
      return { text: "outside the repo, kept only as a hash", tone: "blue" };
    case "redacted":
      return { text: "redacted", tone: "default" };
    case "path":
      return { text: path ?? "", tone: "default" };
  }
}
