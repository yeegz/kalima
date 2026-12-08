import { Detail } from "@raycast/api";
import { useEffect, useState } from "react";
import { parseJsonOutput, runKalima } from "./kalima";

interface KalimaStatus {
  version: string;
  selected_model: string;
  spoken_languages: string[];
  post_process_enabled: boolean;
  post_process_provider_id: string;
  autostart_enabled: boolean;
  update_checks_enabled: boolean;
}

export default function StatusCommand() {
  const [status, setStatus] = useState<KalimaStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    runKalima(["--status", "--json"])
      .then((raw) => setStatus(parseJsonOutput<KalimaStatus>(raw)))
      .catch((err) =>
        setError(err instanceof Error ? err.message : String(err)),
      );
  }, []);

  if (error) {
    return <Detail markdown={`# Kalima not found\n\n\`${error}\``} />;
  }
  if (!status) {
    return <Detail isLoading markdown="Loading Kalima status..." />;
  }

  const md = [
    `# Kalima v${status.version}`,
    "",
    `- **Speech model:** \`${status.selected_model || "none"}\``,
    `- **Spoken languages:** ${status.spoken_languages.join(", ") || "not set"}`,
    `- **Tidy up my words:** ${status.post_process_enabled ? `On (${status.post_process_provider_id})` : "Off"}`,
    `- **Open at login:** ${status.autostart_enabled ? "On" : "Off"}`,
    `- **Automatic update checks:** ${status.update_checks_enabled ? "On" : "Off"}`,
  ].join("\n");

  return <Detail markdown={md} />;
}
