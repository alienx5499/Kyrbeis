import { ApiError, ErrorView } from "@kyrbeis/console-kit";
import { HomeView } from "../components/home/HomeView.js";
import { createClient } from "../lib/client.js";
import { readConfig } from "../lib/config.js";
import { loadHome } from "../lib/home.js";

export const dynamic = "force-dynamic";

export default async function Page() {
  const config = readConfig(process.env);
  try {
    return <HomeView data={await loadHome(createClient(config.apiUrl, fetch), config.ledgerId)} />;
  } catch (e) {
    if (e instanceof ApiError) return <ErrorView error={e} />;
    throw e;
  }
}
