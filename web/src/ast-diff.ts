export type DiffLineType = "context" | "added" | "removed";

export interface DiffLine {
  type: DiffLineType;
  text: string;
}

export function diffLines(before: string, after: string): DiffLine[] {
  const a = before.split("\n");
  const b = after.split("\n");
  const table = computeLcsTable(a, b);
  const result: DiffLine[] = [];
  let i = a.length;
  let j = b.length;
  while (i > 0 && j > 0) {
    if (a[i - 1] === b[j - 1]) {
      result.push({ type: "context", text: a[i - 1] });
      i -= 1;
      j -= 1;
    } else if (table[i - 1][j] >= table[i][j - 1]) {
      result.push({ type: "removed", text: a[i - 1] });
      i -= 1;
    } else {
      result.push({ type: "added", text: b[j - 1] });
      j -= 1;
    }
  }
  while (i > 0) {
    result.push({ type: "removed", text: a[i - 1] });
    i -= 1;
  }
  while (j > 0) {
    result.push({ type: "added", text: b[j - 1] });
    j -= 1;
  }
  result.reverse();
  return result;
}

function computeLcsTable(a: string[], b: string[]): number[][] {
  const table: number[][] = Array.from({ length: a.length + 1 }, () =>
    new Array<number>(b.length + 1).fill(0),
  );
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i][j] =
        a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1]);
    }
  }
  return table;
}

export function renderDiffHtml(lines: DiffLine[]): string {
  return lines
    .map((line) => {
      const escaped = escapeHtml(line.text);
      if (line.type === "added") {
        return `<span class="diff-line-added">+ ${escaped}</span>`;
      }
      if (line.type === "removed") {
        return `<span class="diff-line-removed">- ${escaped}</span>`;
      }
      return `<span class="diff-line-context">  ${escaped}</span>`;
    })
    .join("\n");
}

function escapeHtml(value: string): string {
  return value.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
