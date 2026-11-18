export const MAX_CONCURRENT = 8;

/** Action rows shown at first, and added by each "show more" (N6.2). */
export const ACTION_PAGE_SIZE = 20;

export type Limited = <T>(task: () => Promise<T>) => Promise<T>;

/** Runs at most `limit` tasks at once across every caller that shares the returned function. */
export function limiter(limit: number = MAX_CONCURRENT): Limited {
  let active = 0;
  const waiting: Array<() => void> = [];
  const release = () => {
    active -= 1;
    waiting.shift()?.();
  };
  return async <T>(task: () => Promise<T>) => {
    if (active >= limit) await new Promise<void>((resolve) => waiting.push(resolve));
    active += 1;
    try {
      return await task();
    } finally {
      release();
    }
  };
}
