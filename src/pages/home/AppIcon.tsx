import React, { useEffect, useState } from "react";
import { commands } from "@/bindings";
import { ActionGlyph, NavGlyph } from "@/components/shell/Glyph";

/** Icon URLs by app id, asked for once per app per session. */
const icons = new Map<string, Promise<string | null>>();

/** A URL for an app's real icon, or null when it has none to draw. */
export const appIconSrc = (appId: string): Promise<string | null> => {
  let found = icons.get(appId);
  if (!found) {
    found = commands
      .getAppIconPng(appId)
      .then((png) =>
        png?.length
          ? URL.createObjectURL(
              new Blob([Uint8Array.from(png)], { type: "image/png" }),
            )
          : null,
      )
      .catch(() => null);
    icons.set(appId, found);
    // A site's icon is fetched in the background the first time: forget a
    // miss so the next row asks again and shows it once it has arrived.
    void found.then((u) => {
      if (u === null) icons.delete(appId);
    });
  }
  return found;
};

export const useAppIcon = (appId: string | null | undefined) => {
  const [loaded, setLoaded] = useState<{ id: string; url: string | null }>();
  useEffect(() => {
    if (!appId) return;
    let alive = true;
    appIconSrc(appId).then((url) => alive && setLoaded({ id: appId, url }));
    return () => {
      alive = false;
    };
  }, [appId]);
  return loaded?.id === appId ? (loaded?.url ?? null) : null;
};

/**
 * An app's real icon (rows, the App filter, the first day). Without one (an
 * older entry, a transcribed file, or no icon to draw) it's a plain tile
 * with the app or file glyph, the same size, so rows never jump.
 */
export const AppIcon: React.FC<{
  appId: string | null | undefined;
  name: string;
  size?: number;
  file?: boolean;
  className?: string;
}> = ({ appId, name, size = 28, file = false, className = "appicon" }) => {
  const src = useAppIcon(file ? null : appId);
  const [broken, setBroken] = useState<string>();
  if (src && broken !== src) {
    return (
      <img
        src={src}
        alt={name}
        width={size}
        height={size}
        className={className}
        draggable={false}
        onError={() => setBroken(src)}
      />
    );
  }
  return (
    <span
      className="home-apptile"
      style={{ width: size, height: size }}
      aria-hidden={!name || undefined}
      role={name ? "img" : undefined}
      aria-label={name || undefined}
    >
      {file ? (
        <ActionGlyph name="file" />
      ) : (
        <NavGlyph name="app" className="gi" />
      )}
    </span>
  );
};
