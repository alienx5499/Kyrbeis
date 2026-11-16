// Test stub for next/font/google: records the options and returns a fake class name per variable.
export interface FontOptions {
  weight?: string | string[];
  subsets?: string[];
  display?: string;
  variable?: string;
}

export const fontCalls: Record<string, FontOptions> = {};

function make(name: string) {
  return (options: FontOptions) => {
    fontCalls[name] = options;
    const variable = `stub-var${options.variable ?? ""}`;
    return { variable, className: `stub-class-${name}`, style: { fontFamily: name } };
  };
}

export const Caveat_Brush = make("Caveat_Brush");
export const Kalam = make("Kalam");
export const IBM_Plex_Mono = make("IBM_Plex_Mono");
