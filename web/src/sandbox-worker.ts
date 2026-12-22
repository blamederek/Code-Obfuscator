interface RunRequest {
  code: string;
}

interface RunResult {
  success: boolean;
  logs: string[];
  error: string | null;
}

self.onmessage = (event: MessageEvent<RunRequest>) => {
  const logs: string[] = [];
  (self as unknown as { print: (value: unknown) => void }).print = (value: unknown) => {
    logs.push(formatValue(value));
  };
  try {
    const run = new Function(event.data.code);
    run();
    const result: RunResult = { success: true, logs, error: null };
    self.postMessage(result);
  } catch (error) {
    const result: RunResult = { success: false, logs, error: formatValue(error) };
    self.postMessage(result);
  }
};

function formatValue(value: unknown): string {
  if (value instanceof Error) {
    return value.message;
  }
  if (typeof value === "object" && value !== null) {
    try {
      return JSON.stringify(value);
    } catch {
      return String(value);
    }
  }
  return String(value);
}
