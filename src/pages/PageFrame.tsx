import React from "react";

/**
 * One page of the main window (main-window board, `.page`): the 25 px
 * Alexandria title, an optional aside on the right (Home's week line), then
 * the content. The page scrolls; the title scrolls with it.
 */
export const PageFrame: React.FC<{
  title: string;
  aside?: React.ReactNode;
  children: React.ReactNode;
  /** Fill the height instead of scrolling (Models' table scrolls itself). */
  fill?: boolean;
}> = ({ title, aside, children, fill }) => (
  <div className="page" style={fill ? { overflow: "hidden" } : undefined}>
    <div className="page-inner" style={fill ? { height: "100%" } : undefined}>
      <header
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 16,
        }}
      >
        <h1 className="pagetitle">{title}</h1>
        {aside}
      </header>
      {children}
    </div>
  </div>
);
