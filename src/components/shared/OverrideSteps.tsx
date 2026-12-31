import React from "react";
import { Trans } from "react-i18next";
import "./overrideSteps.css";

const STEPS = ["add", "override", "confirm"];

/** macOS 27.3: where to click in System Settings so Kalima may control every
 * app. With only some apps chosen, it has to be removed there first. */
export const OverrideSteps: React.FC<{ chosen: boolean }> = ({ chosen }) => {
  const line = (key: string) => (
    <Trans
      i18nKey={`onboarding.permissions.override.${key}`}
      components={{ b: <b /> }}
    />
  );
  return (
    <div className="override-steps">
      {chosen && <p>{line("chosen")}</p>}
      <ol>
        {STEPS.map((step) => (
          <li key={step}>{line(step)}</li>
        ))}
      </ol>
    </div>
  );
};
