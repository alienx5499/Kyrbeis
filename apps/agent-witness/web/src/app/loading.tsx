import { Timeline } from "../components/Timeline.js";

export default function Loading() {
  return <Timeline result={{ kind: "loading" }} />;
}
