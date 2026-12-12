import { afterEach, describe, expect, it, vi } from "vitest";
import { startInputLease } from "../packages/autocomplete/src/hooks/inputLease";

afterEach(() => {
  vi.useRealTimers();
});

describe("completion input lease heartbeat", () => {
  it("keeps at most one stalled IPC request in flight", async () => {
    vi.useFakeTimers();
    let resolve!: () => void;
    const pending = new Promise<void>((done) => {
      resolve = done;
    });
    const renew = vi
      .fn()
      .mockReturnValueOnce(pending)
      .mockResolvedValue(undefined);
    const stop = startInputLease(renew, vi.fn());
    await vi.advanceTimersByTimeAsync(2000);
    expect(renew).toHaveBeenCalledTimes(1);
    resolve();
    await vi.advanceTimersByTimeAsync(200);
    expect(renew).toHaveBeenCalledTimes(2);
    stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(renew).toHaveBeenCalledTimes(2);
  });

  it("shares the in-flight limit across effect cleanup and a new session", async () => {
    vi.useFakeTimers();
    let resolve!: () => void;
    const pending = new Promise<void>((done) => {
      resolve = done;
    });
    const oldSession = vi.fn().mockReturnValue(pending);
    const newSession = vi.fn().mockResolvedValue(undefined);
    const flight = { pending: false };
    const stopOld = startInputLease(oldSession, vi.fn(), flight);
    await vi.advanceTimersByTimeAsync(0);
    stopOld();
    const stopNew = startInputLease(newSession, vi.fn(), flight);
    await vi.advanceTimersByTimeAsync(1000);
    expect(oldSession).toHaveBeenCalledTimes(1);
    expect(newSession).not.toHaveBeenCalled();
    resolve();
    await vi.advanceTimersByTimeAsync(200);
    expect(newSession).toHaveBeenCalledTimes(1);
    stopNew();
  });

  it("does not renew after cleanup, including a queued initial microtask", async () => {
    vi.useFakeTimers();
    const renew = vi.fn().mockResolvedValue(undefined);
    const stop = startInputLease(renew, vi.fn());
    stop();
    await vi.advanceTimersByTimeAsync(2000);
    expect(renew).not.toHaveBeenCalled();
  });

  it("recovers after a failed IPC request without flooding diagnostics", async () => {
    vi.useFakeTimers();
    const renew = vi.fn().mockRejectedValue(new Error("broker unavailable"));
    const report = vi.fn();
    const stop = startInputLease(renew, report);
    await vi.advanceTimersByTimeAsync(600);
    expect(renew.mock.calls.length).toBeGreaterThan(1);
    expect(report).toHaveBeenCalledTimes(1);
    renew.mockResolvedValue(undefined);
    await vi.advanceTimersByTimeAsync(200);
    renew.mockRejectedValue(new Error("new failure"));
    await vi.advanceTimersByTimeAsync(200);
    expect(report).toHaveBeenCalledTimes(2);
    stop();
  });

  it("keeps cleanup operational when diagnostic reporting throws", async () => {
    vi.useFakeTimers();
    const renew = vi.fn(() => {
      throw new Error("synchronous failure");
    });
    const stop = startInputLease(renew, () => {
      throw new Error("logging failed");
    });
    await vi.advanceTimersByTimeAsync(400);
    const before = renew.mock.calls.length;
    expect(before).toBeGreaterThan(1);
    stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(renew).toHaveBeenCalledTimes(before);
  });
});
