import { DbaFlow } from "../../components/dba/DbaFlow.js";

/** /dba: composition root for the sandbox flow; the client component wires the real fetchers. */
export default function Page() {
  return <DbaFlow />;
}
