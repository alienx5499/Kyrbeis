export type Side = "left" | "right";

/**
 * Which side each path node joins on, in the order an inclusion proof is checked
 * (RFC 9162 section 2.1.3.2). "left" means the node sits to the left of the running hash.
 * Stops early if the walk ends before `count` steps.
 */
export function pathSides(leafIndex: number, treeSize: number, count: number): Side[] {
  const sides: Side[] = [];
  let fn = leafIndex;
  let sn = treeSize - 1;
  for (let i = 0; i < count && sn > 0; i++) {
    if (fn % 2 === 1 || fn === sn) {
      sides.push("left");
      if (fn % 2 === 0) {
        while (fn % 2 === 0 && fn !== 0) {
          fn = Math.floor(fn / 2);
          sn = Math.floor(sn / 2);
        }
      }
    } else {
      sides.push("right");
    }
    fn = Math.floor(fn / 2);
    sn = Math.floor(sn / 2);
  }
  return sides;
}
