import { Action, ActionPanel, List } from "@raycast/api";
import { useEffect, useState } from "react";
import { parseJsonOutput, runKalima } from "./kalima";

interface HistoryEntry {
  id: number;
  title: string;
  transcription_text: string;
  post_processed_text: string | null;
  use_said?: boolean;
  app_name?: string | null;
}

export default function SearchHistoryCommand() {
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    runKalima(["--history", "50", "--json"])
      .then((raw) => setEntries(parseJsonOutput<HistoryEntry[]>(raw)))
      .catch(() => setEntries([]))
      .finally(() => setLoading(false));
  }, []);

  return (
    <List isLoading={loading} searchBarPlaceholder="Search Kalima history...">
      {entries.map((entry) => {
        const text =
          !entry.use_said && entry.post_processed_text?.trim()
            ? entry.post_processed_text
            : entry.transcription_text;
        return (
          <List.Item
            key={entry.id}
            title={text}
            subtitle={entry.app_name ?? undefined}
            accessories={[{ text: entry.title }]}
            actions={
              <ActionPanel>
                <Action.CopyToClipboard content={text} />
                <Action.Paste content={text} />
              </ActionPanel>
            }
          />
        );
      })}
    </List>
  );
}
