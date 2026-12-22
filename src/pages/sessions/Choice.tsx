import React from "react";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { ActionGlyphName } from "@/components/shell/glyphs";
import { Tooltip } from "@/components/ui/Tooltip";
import { BoardSwitch } from "../styles/controls";

type ChoiceProps = {
  glyph: ActionGlyphName;
  label: string;
  /** What is written beside it, when that says more than its name. */
  shown?: string;
  on: boolean;
  onChange: (on: boolean) => void;
};

const Row: React.FC<ChoiceProps & { "aria-describedby"?: string }> = ({
  glyph,
  label,
  shown = label,
  on,
  onChange,
  "aria-describedby": describedBy,
}) => (
  <label className="k-start-system">
    <BoardSwitch
      on={on}
      label={label}
      onChange={onChange}
      describedBy={describedBy}
    />
    <ActionGlyph name={glyph} />
    <span>{shown}</span>
  </label>
);

/** A switch on the start card; what it does shows on hover and on focus. */
export const Choice: React.FC<ChoiceProps & { tip: string }> = ({
  tip,
  ...row
}) => (
  <Tooltip text={tip}>
    <Row {...row} />
  </Tooltip>
);
