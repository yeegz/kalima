/** Every shortcut and its row, in the order of Settings › Shortcuts. */
export const SHORTCUT_ROWS = [
  ["transcribe", "hold"],
  ["hands_free", "free"],
  ["edit_selection", "voiceEdit"],
  ["paste_last", "last"],
  ["swap_said", "swap"],
  ["switch_language", "lang"],
  ["record_session", "record"],
  ["read_script", "readScript"],
  ["answer_question", "answer"],
  ["translate", "tr"],
  ["cancel", "esc"],
] as const;

/** The translation key of a shortcut's name, as its row shows it. */
export const shortcutNameKey = (binding: string) => {
  const row = SHORTCUT_ROWS.find(([id]) => id === binding)?.[1];
  return row
    ? `kalimaSettings.rows.${row}.name`
    : `settings.general.shortcut.bindings.${binding}.name`;
};
