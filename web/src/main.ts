import { basicSetup, EditorView } from "codemirror";
import { EditorState } from "@codemirror/state";
import { javascript } from "@codemirror/lang-javascript";

import { PRESETS } from "./presets";
import { runObfuscate, type Metrics, type ObfuscateOptions } from "./obfuscator";
import { diffLines, renderDiffHtml } from "./ast-diff";
import { runInSandbox, type SandboxResult } from "./sandbox";

interface PassToggleDefinition {
  key: keyof Omit<ObfuscateOptions, "seed">;
  label: string;
}

const PASS_TOGGLES: PassToggleDefinition[] = [
  { key: "mangleIdentifiers", label: "Identifier Mangling" },
  { key: "encodeStrings", label: "String Encoding" },
  { key: "obfuscateConstants", label: "Constant Obfuscation" },
  { key: "injectDeadCode", label: "Dead Code Injection" },
  { key: "flattenControlFlow", label: "Control-Flow Flattening" },
];

const options: ObfuscateOptions = {
  mangleIdentifiers: false,
  encodeStrings: false,
  obfuscateConstants: false,
  injectDeadCode: false,
  flattenControlFlow: false,
  seed: 1,
};

let sourceView: EditorView;
let obfuscatedView: EditorView;
let pipelineToken = 0;
let debounceTimer: number | undefined;

function readOnlyExtensions() {
  return [basicSetup, javascript(), EditorState.readOnly.of(true)];
}

function createSourceEditor(initialDoc: string): EditorView {
  return new EditorView({
    parent: document.getElementById("source-editor") as HTMLElement,
    state: EditorState.create({
      doc: initialDoc,
      extensions: [
        basicSetup,
        javascript(),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            schedulePipeline();
          }
        }),
      ],
    }),
  });
}

function createObfuscatedEditor(): EditorView {
  return new EditorView({
    parent: document.getElementById("obfuscated-editor") as HTMLElement,
    state: EditorState.create({ doc: "", extensions: readOnlyExtensions() }),
  });
}

function setObfuscatedContent(code: string) {
  obfuscatedView.setState(EditorState.create({ doc: code, extensions: readOnlyExtensions() }));
}

function populatePresetSelect() {
  const select = document.getElementById("preset") as HTMLSelectElement;
  select.innerHTML = "";
  for (const preset of PRESETS) {
    const option = document.createElement("option");
    option.value = preset.id;
    option.textContent = preset.label;
    select.appendChild(option);
  }
  select.addEventListener("change", () => {
    const preset = PRESETS.find((candidate) => candidate.id === select.value);
    if (!preset) {
      return;
    }
    sourceView.dispatch({
      changes: { from: 0, to: sourceView.state.doc.length, insert: preset.source },
    });
  });
}

function populatePassToggles() {
  const container = document.getElementById("pass-toggles") as HTMLElement;
  container.innerHTML = "";
  for (const toggle of PASS_TOGGLES) {
    const label = document.createElement("label");
    label.className = "pass-toggle";
    const input = document.createElement("input");
    input.type = "checkbox";
    input.checked = options[toggle.key];
    input.addEventListener("change", () => {
      options[toggle.key] = input.checked;
      schedulePipeline();
    });
    label.appendChild(input);
    label.appendChild(document.createTextNode(toggle.label));
    container.appendChild(label);
  }
}

function setupTabs() {
  const buttons = document.querySelectorAll<HTMLButtonElement>(".tab-button");
  const panels = document.querySelectorAll<HTMLDivElement>(".tab-panel");
  buttons.forEach((button) => {
    button.addEventListener("click", () => {
      buttons.forEach((candidate) => candidate.classList.remove("active"));
      panels.forEach((candidate) => candidate.classList.remove("active"));
      button.classList.add("active");
      const target = button.dataset.tab;
      const panel = document.querySelector(`.tab-panel[data-panel="${target}"]`);
      panel?.classList.add("active");
    });
  });
}

function schedulePipeline() {
  window.clearTimeout(debounceTimer);
  debounceTimer = window.setTimeout(() => {
    void runPipeline();
  }, 250);
}

function setStatus(message: string, isError: boolean) {
  const status = document.getElementById("status-line") as HTMLElement;
  status.textContent = message;
  status.classList.toggle("error", isError);
}

function resetMetrics() {
  (document.getElementById("metric-time") as HTMLElement).textContent = "--";
  (document.getElementById("metric-original-bytes") as HTMLElement).textContent = "--";
  (document.getElementById("metric-obfuscated-bytes") as HTMLElement).textContent = "--";
  (document.getElementById("metric-entropy") as HTMLElement).textContent = "--";
}

function updateMetrics(metrics: Metrics | null, elapsedMs: number) {
  (document.getElementById("metric-time") as HTMLElement).textContent = `${elapsedMs.toFixed(2)} ms`;
  if (!metrics) {
    resetMetrics();
    return;
  }
  (document.getElementById("metric-original-bytes") as HTMLElement).textContent =
    `${metrics.originalBytes} B`;
  (document.getElementById("metric-obfuscated-bytes") as HTMLElement).textContent =
    `${metrics.obfuscatedBytes} B`;
  const sign = metrics.entropyIncrease >= 0 ? "+" : "";
  (document.getElementById("metric-entropy") as HTMLElement).textContent =
    `${sign}${metrics.entropyIncrease.toFixed(3)} bits/B`;
}

function renderAstDiff(originalAst: unknown, obfuscatedAst: unknown) {
  const before = JSON.stringify(originalAst, null, 2);
  const after = JSON.stringify(obfuscatedAst, null, 2);
  const lines = diffLines(before, after);
  (document.getElementById("ast-diff") as HTMLElement).innerHTML = renderDiffHtml(lines);
}

function formatRunLines(result: SandboxResult): string[] {
  if (result.timedOut) {
    return ["  (timed out)"];
  }
  if (!result.success) {
    return [`  error: ${result.error}`];
  }
  if (result.logs.length === 0) {
    return ["  (no output)"];
  }
  return result.logs.map((line) => `  ${line}`);
}

async function compareExecution(originalSource: string, obfuscatedCode: string, token: number) {
  const [originalResult, obfuscatedResult] = await Promise.all([
    runInSandbox(originalSource),
    runInSandbox(obfuscatedCode),
  ]);
  if (token !== pipelineToken) {
    return;
  }
  const output = document.getElementById("execution-output") as HTMLElement;
  const identical =
    originalResult.success === obfuscatedResult.success &&
    JSON.stringify(originalResult.logs) === JSON.stringify(obfuscatedResult.logs);
  output.classList.toggle("diverged", !identical);
  const lines: string[] = [];
  lines.push(identical ? "MATCH: identical runtime output" : "MISMATCH: outputs differ");
  lines.push("");
  lines.push("original:");
  lines.push(...formatRunLines(originalResult));
  lines.push("");
  lines.push("obfuscated:");
  lines.push(...formatRunLines(obfuscatedResult));
  output.textContent = lines.join("\n");
}

async function runPipeline() {
  const token = ++pipelineToken;
  const source = sourceView.state.doc.toString();
  setStatus("Obfuscating...", false);
  try {
    const { response, elapsedMs } = await runObfuscate(source, options);
    if (token !== pipelineToken) {
      return;
    }
    if (!response.success) {
      setStatus(`Parse error: ${response.error}`, true);
      setObfuscatedContent("");
      (document.getElementById("ast-diff") as HTMLElement).textContent = "";
      (document.getElementById("execution-output") as HTMLElement).textContent = "";
      resetMetrics();
      return;
    }
    setObfuscatedContent(response.obfuscatedCode);
    renderAstDiff(response.originalAst, response.obfuscatedAst);
    updateMetrics(response.metrics, elapsedMs);
    setStatus("Ready", false);
    await compareExecution(source, response.obfuscatedCode, token);
  } catch (error) {
    if (token !== pipelineToken) {
      return;
    }
    setStatus(`Engine error: ${(error as Error).message}`, true);
  }
}

function main() {
  populatePresetSelect();
  populatePassToggles();
  setupTabs();
  sourceView = createSourceEditor(PRESETS[0].source);
  obfuscatedView = createObfuscatedEditor();
  const presetSelect = document.getElementById("preset") as HTMLSelectElement;
  presetSelect.value = PRESETS[0].id;
  void runPipeline();
}

main();
