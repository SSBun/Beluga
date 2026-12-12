// A stalled IPC request must not accumulate more requests or keep a dead view's lease alive.
export function startInputLease(
  renew: () => Promise<unknown>,
  reportFailure: (error: unknown) => void,
  flight = { pending: false },
): () => void {
  let active = true;
  let reported = false;
  const beat = () => {
    if (!active || flight.pending) return;
    flight.pending = true;
    void Promise.resolve()
      .then(() => (active ? renew() : undefined))
      .then(() => {
        reported = false;
      })
      .catch((error: unknown) => {
        if (!active || reported) return;
        reported = true;
        // Diagnostics cannot break the input lease's progress or cleanup.
        try {
          reportFailure(error);
        } catch {
          /* Leave input recovery independent of logging. */
        }
      })
      .finally(() => {
        flight.pending = false;
      });
  };
  beat();
  const timer = setInterval(beat, 200);
  return () => {
    active = false;
    clearInterval(timer);
  };
}
