// Input parsers shared between text-area and file-upload paths.

export function parsePauliList(input: string): string[] {
  return input
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0 && !l.startsWith("#"));
}

/**
 * Accept either a JSON 2D array (number[][]) or whitespace-separated rows,
 * one row per line. Returns a square 0/1 matrix or throws.
 */
export function parseAdjacency(input: string): number[][] {
  const trimmed = input.trim();
  if (trimmed.length === 0) {
    throw new Error("Adjacency input is empty");
  }
  // Try JSON first.
  if (trimmed.startsWith("[")) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(trimmed);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      throw new Error(`Adjacency: failed to parse as JSON: ${msg}`);
    }
    if (!Array.isArray(parsed)) {
      throw new Error("Adjacency: top-level JSON value must be an array");
    }
    const matrix: number[][] = [];
    for (let i = 0; i < parsed.length; i++) {
      const row = parsed[i];
      if (!Array.isArray(row)) {
        throw new Error(`Adjacency: row ${i} is not an array`);
      }
      const intRow: number[] = [];
      for (let j = 0; j < row.length; j++) {
        const v = row[j];
        if (typeof v !== "number" || !Number.isFinite(v)) {
          throw new Error(`Adjacency[${i}][${j}]: expected number, got ${typeof v}`);
        }
        intRow.push(v);
      }
      matrix.push(intRow);
    }
    return matrix;
  }

  // Otherwise: whitespace-separated rows.
  const matrix: number[][] = [];
  const lines = trimmed.split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (line.length === 0 || line.startsWith("#")) continue;
    const cells = line.split(/[\s,]+/).filter((s) => s.length > 0);
    const row = cells.map((s, j) => {
      const n = Number(s);
      if (!Number.isFinite(n)) {
        throw new Error(`Adjacency: row ${i + 1}, column ${j + 1}: "${s}" is not a number`);
      }
      return n;
    });
    matrix.push(row);
  }
  if (matrix.length === 0) {
    throw new Error("Adjacency: no non-empty rows found");
  }
  return matrix;
}

export function readFileAsText(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(typeof reader.result === "string" ? reader.result : "");
    reader.onerror = () => reject(reader.error ?? new Error("File read failed"));
    reader.readAsText(file);
  });
}
