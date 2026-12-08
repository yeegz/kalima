import {
  Action,
  ActionPanel,
  Clipboard,
  Form,
  getSelectedText,
  showToast,
  Toast,
} from "@raycast/api";
import { useEffect, useState } from "react";
import { parseJsonOutput, runKalimaWithStdin } from "./kalima";

interface TransformResponse {
  instruction: string;
  selection: string;
  transformed: string;
}

const QUICK_INSTRUCTIONS = [
  "Make this shorter and more direct",
  "Fix grammar and spelling while keeping my voice",
  "Convert to a clean bulleted list",
  "Make this more polite and professional",
  "Turn this into a clear AI coding prompt",
];

export default function TransformSelectionCommand() {
  const [selection, setSelection] = useState("");
  const [instruction, setInstruction] = useState(QUICK_INSTRUCTIONS[0]);
  const [result, setResult] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    getSelectedText()
      .then((text) => setSelection(text.trim()))
      .catch(() => {});
  }, []);

  async function handleSubmit(values: {
    instruction: string;
    selection: string;
  }) {
    const inst = values.instruction.trim();
    const sel = values.selection.trim();
    if (!inst || !sel) {
      await showToast({
        style: Toast.Style.Failure,
        title: "Provide both instruction and text",
      });
      return;
    }

    setLoading(true);
    try {
      const raw = await runKalimaWithStdin(
        ["--transform-stdin", "--json"],
        JSON.stringify({ instruction: inst, selection: sel }),
        45_000,
      );
      const parsed = parseJsonOutput<TransformResponse>(raw);
      setResult(parsed.transformed);
      await showToast({
        style: Toast.Style.Success,
        title: "Text transformed",
      });
    } catch (err) {
      await showToast({
        style: Toast.Style.Failure,
        title: "Transformation failed",
        message: err instanceof Error ? err.message : String(err),
      });
    } finally {
      setLoading(false);
    }
  }

  return (
    <Form
      isLoading={loading}
      actions={
        <ActionPanel>
          <Action.SubmitForm title="Transform Text" onSubmit={handleSubmit} />
          {result && (
            <>
              <Action
                title="Paste Result"
                onAction={async () => {
                  await Clipboard.paste(result);
                }}
              />
              <Action.CopyToClipboard title="Copy Result" content={result} />
            </>
          )}
        </ActionPanel>
      }
    >
      <Form.TextField
        id="instruction"
        title="Instruction"
        placeholder="e.g. Make shorter, convert to bullets, fix grammar..."
        value={instruction}
        onChange={setInstruction}
      />
      <Form.TextArea
        id="selection"
        title="Selected Text"
        placeholder="Paste or select text to transform"
        value={selection}
        onChange={setSelection}
      />
      {result && <Form.Description title="Result" text={result} />}
    </Form>
  );
}
