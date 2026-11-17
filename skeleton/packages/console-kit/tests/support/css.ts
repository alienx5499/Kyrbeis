/** Body of the first rule whose selector is exactly `selector`, outside any @media block. */
export function ruleBody(css: string, selector: string): string {
  const esc = selector.replace(/[.\\^$*+?()[\]{}|]/g, "\\$&");
  const m = new RegExp(`(?:^|\\})\\s*${esc}\\s*\\{([^}]*)\\}`).exec(css);
  if (!m?.[1]) throw new Error(`no rule for ${selector}`);
  return m[1];
}

/** Body of `selector` inside the @media blocks whose query is exactly `query`, e.g. `(min-width:900px)`. */
export function mediaRuleBody(css: string, query: string, selector: string): string {
  const head = `@media ${query}{`;
  let inner = "";
  for (let at = css.indexOf(head); at !== -1; at = css.indexOf(head, at + 1)) {
    let depth = 1;
    let i = at + head.length;
    while (i < css.length && depth > 0) {
      if (css[i] === "{") depth++;
      else if (css[i] === "}") depth--;
      i++;
    }
    inner += `${css.slice(at + head.length, i - 1)}\n`;
  }
  if (inner === "") throw new Error(`no @media ${query}`);
  return ruleBody(inner, selector);
}
