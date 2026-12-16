import { useEffect, useState } from "react";
import { WindowPosition } from "@beluga/api-bindings";
import { DOC_WIDTH, DOC_GAP, type DocPosition } from "../components/Documentation";

type Frame = Parameters<typeof WindowPosition.isValidFrame>[0];
export async function chooseDocPosition(frame: Frame, available: number, probe = WindowPosition.isValidFrame): Promise<DocPosition> {
  if (frame.width > available) return "bottom";
  if (!(await probe(frame)).isClipped) return "right";
  const left = await probe({ ...frame, anchorX: -DOC_WIDTH - DOC_GAP });
  return left.isClipped ? "bottom" : "left";
}

export function useDocumentationLayout(show: boolean, width: number, height: number, buffer: string, session?: string) {
  const [position, setPosition] = useState<DocPosition>("bottom");
  const available = Math.max(1, (window.screen.availWidth || 1024) - 16);
  const list = Math.min(width, available);
  const sideWidth = list + DOC_GAP + DOC_WIDTH + 10;
  const maxHeight = Math.min(230, Math.max(100, (window.screen.availHeight || 800) * 0.3));
  useEffect(() => {
    if (!show) return;
    let active = true;
    const frame = { width: sideWidth, height: Math.max(maxHeight, height) + 10, anchorX: 0 };
    void chooseDocPosition(frame, available).catch(() => "bottom" as const).then((next) => {
      if (active) setPosition(next);
    });
    return () => { active = false; };
  }, [show, sideWidth, available, maxHeight, height, buffer, session]);
  const stacked = show && position === "bottom";
  const listWidth = stacked ? Math.min(available, Math.max(list, DOC_WIDTH)) : list;
  return {
    position, stacked, listWidth,
    anchorX: position === "left" ? -DOC_WIDTH - DOC_GAP : 0,
    docWidth: stacked ? listWidth : DOC_WIDTH,
    docHeight: stacked ? Math.min(150, maxHeight) : maxHeight,
  };
}
