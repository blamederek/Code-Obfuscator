export interface SandboxResult {
  success: boolean;
  logs: string[];
  error: string | null;
  timedOut: boolean;
}

export function runInSandbox(code: string, timeoutMs = 2000): Promise<SandboxResult> {
  return new Promise((resolve) => {
    const worker = new Worker(new URL("./sandbox-worker.ts", import.meta.url), {
      type: "module",
    });
    let settled = false;

    const finish = (result: SandboxResult) => {
      if (settled) {
        return;
      }
      settled = true;
      window.clearTimeout(timer);
      worker.terminate();
      resolve(result);
    };

    const timer = window.setTimeout(() => {
      finish({ success: false, logs: [], error: "execution timed out", timedOut: true });
    }, timeoutMs);

    worker.onmessage = (event: MessageEvent<{ success: boolean; logs: string[]; error: string | null }>) => {
      finish({ ...event.data, timedOut: false });
    };

    worker.onerror = (event: ErrorEvent) => {
      finish({ success: false, logs: [], error: event.message, timedOut: false });
    };

    worker.postMessage({ code });
  });
}
