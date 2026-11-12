import { ApiError } from "@kyrbeis/console-kit";
import { ActionDetailView } from "../../../components/ActionDetailView.js";
import { ErrorView } from "../../../components/States.js";
import { createClient } from "../../../lib/client.js";
import { readConfig } from "../../../lib/config.js";
import { loadAction } from "../../../lib/detail.js";

export const dynamic = "force-dynamic";

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const config = readConfig(process.env);
  try {
    const detail = await loadAction(createClient(config.apiUrl, fetch), config.ledgerId, id);
    return <ActionDetailView detail={detail} />;
  } catch (e) {
    if (e instanceof ApiError) return <ErrorView error={e} />;
    throw e;
  }
}
