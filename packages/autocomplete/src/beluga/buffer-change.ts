export type BufferChange = "restored" | "large" | "typed";

// Classify notifications once. Re-parsing the same command after an async
// update must not turn a paste into a keystroke.
export function classifyBufferChange(
  previous: string,
  next: string,
  restored: boolean | undefined,
  lastChange?: BufferChange,
  typedEcho = false,
): BufferChange {
  if (restored) return "restored";
  if (typedEcho && previous !== next) return "typed";
  if (previous === next && lastChange === "large") return "large";
  const singleEdit =
    Math.abs(previous.length - next.length) < 2 &&
    (previous.startsWith(next) || next.startsWith(previous));
  return singleEdit ? "typed" : "large";
}
