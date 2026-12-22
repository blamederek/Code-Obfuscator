export interface ObfuscateOptions {
  mangleIdentifiers: boolean;
  encodeStrings: boolean;
  obfuscateConstants: boolean;
  injectDeadCode: boolean;
  flattenControlFlow: boolean;
  seed: number;
}

export interface Metrics {
  originalBytes: number;
  obfuscatedBytes: number;
  originalEntropy: number;
  obfuscatedEntropy: number;
  entropyIncrease: number;
}

export interface ObfuscateResponse {
  success: boolean;
  obfuscatedCode: string;
  originalAst: unknown;
  obfuscatedAst: unknown;
  metrics: Metrics | null;
  error: string | null;
}

type ObfuscateFn = (source: string, optionsJson: string) => string;

let cachedFn: ObfuscateFn | null = null;
let loadPromise: Promise<ObfuscateFn> | null = null;

async function loadEngine(): Promise<ObfuscateFn> {
  if (cachedFn) {
    return cachedFn;
  }
  if (!loadPromise) {
    loadPromise = import("./wasm/obfuscator_engine.js").then(async (module) => {
      await module.default();
      cachedFn = module.obfuscate;
      return cachedFn;
    });
  }
  return loadPromise;
}

export async function runObfuscate(
  source: string,
  options: ObfuscateOptions,
): Promise<{ response: ObfuscateResponse; elapsedMs: number }> {
  const obfuscate = await loadEngine();
  const start = performance.now();
  const raw = obfuscate(source, JSON.stringify(options));
  const elapsedMs = performance.now() - start;
  const response = JSON.parse(raw) as ObfuscateResponse;
  return { response, elapsedMs };
}
