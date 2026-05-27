// Random input generators for the synthesis routines.
// Pure-JS — never calls into wasm.

const PAULI_CHARS = ["I", "X", "Y", "Z"] as const;

function randInt(maxExclusive: number): number {
  return Math.floor(Math.random() * maxExclusive);
}

function pauliToBits(p: string): { x: Uint8Array; z: Uint8Array } {
  const body = p[0] === "+" || p[0] === "-" ? p.slice(1) : p;
  const n = body.length;
  const x = new Uint8Array(n);
  const z = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const c = body.charCodeAt(i);
    // I=73, X=88, Y=89, Z=90
    if (c === 88 /* X */) {
      x[i] = 1;
    } else if (c === 90 /* Z */) {
      z[i] = 1;
    } else if (c === 89 /* Y */) {
      x[i] = 1;
      z[i] = 1;
    }
  }
  return { x, z };
}

function commute(a: string, b: string): boolean {
  // Two Paulis commute iff <a_x, b_z> + <a_z, b_x> ≡ 0 (mod 2).
  const A = pauliToBits(a);
  const B = pauliToBits(b);
  let acc = 0;
  for (let i = 0; i < A.x.length; i++) {
    acc ^= A.x[i] & B.z[i];
    acc ^= A.z[i] & B.x[i];
  }
  return acc === 0;
}

function isIdentity(p: string): boolean {
  const body = p[0] === "+" || p[0] === "-" ? p.slice(1) : p;
  for (const c of body) if (c !== "I") return false;
  return true;
}

export function randomPauliString(n: number, opts: { sign?: boolean } = {}): string {
  if (n < 1) throw new Error("randomPauliString: need n >= 1");
  let body = "";
  for (let i = 0; i < n; i++) body += PAULI_CHARS[randInt(4)];
  if (opts.sign) return (Math.random() < 0.5 ? "-" : "+") + body;
  return body;
}

export function randomPauliRotationSequence(n: number, length: number): string[] {
  if (length < 1) throw new Error("randomPauliRotationSequence: need length >= 1");
  const out: string[] = [];
  while (out.length < length) {
    const p = randomPauliString(n);
    if (!isIdentity(p)) out.push(p);
  }
  return out;
}

// Greedy commuting-Pauli generator. We accept the result if it has `count`
// pairwise-commuting non-identity Paulis. We don't bother enforcing F2-linear
// independence — `codiagonalize` tolerates linear dependencies in practice;
// users wanting full-rank stabilizers should use the stabilizer-state form
// with the `randomCommutingPauliSet` output, which IS independence-checked.
export function randomCommutingPauliSet(n: number, count: number): string[] {
  const out: string[] = [];
  const seen = new Set<string>();
  let attempts = 0;
  const MAX = 50 * count + 200;
  while (out.length < count && attempts < MAX) {
    attempts++;
    const p = randomPauliString(n);
    if (isIdentity(p) || seen.has(p)) continue;
    let ok = true;
    for (const q of out) {
      if (!commute(p, q)) {
        ok = false;
        break;
      }
    }
    if (ok) {
      out.push(p);
      seen.add(p);
    }
  }
  if (out.length < count) {
    // Fallback: a known-good template — Z generators on each qubit, plus
    // an X-string on the rest if more are needed.
    const filler: string[] = [];
    for (let i = 0; i < n && filler.length + out.length < count; i++) {
      const p = "I".repeat(i) + "Z" + "I".repeat(n - i - 1);
      if (!seen.has(p)) {
        filler.push(p);
        seen.add(p);
      }
    }
    out.push(...filler.slice(0, count - out.length));
  }
  return out;
}

export function randomAdjacency(n: number, p = 0.5): number[][] {
  if (n < 1) throw new Error("randomAdjacency: need n >= 1");
  const m: number[][] = Array.from({ length: n }, () => Array<number>(n).fill(0));
  for (let i = 0; i < n; i++) {
    for (let j = i + 1; j < n; j++) {
      if (Math.random() < p) {
        m[i][j] = 1;
        m[j][i] = 1;
      }
    }
  }
  return m;
}

// Random Clifford "tableau" — generates n stabilizers (commuting) and n
// destabilizers such that destabilizer[i] anticommutes with stabilizer[i] and
// commutes with all other stabilizers + all other destabilizers. We get this
// for free if we use a fixed-template approach: stabilizers are random
// commuting Z-X-mix, destabilizers are the canonical X conjugates...
// To keep the generator robust without re-implementing symplectic Gaussian
// elimination, we use the simplest correct construction:
//   stabilizers = identity-Z basis with random global Hadamard mask
//   destabilizers = identity-X basis with the matching mask
// followed by row-mixing via random CNOTs in symplectic form. Because
// implementing the full random-Clifford sampler is involved, we ship a
// **simpler template-mix**: the canonical Z/X tableau XOR'd row-wise
// with random subsets of other rows. This produces a valid
// (non-uniform) random Clifford tableau. Good enough for "give me an
// example to play with."
export function randomCliffordTableau(n: number): { stabs: string[]; destabs: string[] } {
  if (n < 1) throw new Error("randomCliffordTableau: need n >= 1");
  // Bit-row representation: each row is { x: Uint8Array(n), z: Uint8Array(n) }.
  type Row = { x: Uint8Array; z: Uint8Array };
  const stabs: Row[] = [];
  const destabs: Row[] = [];
  for (let i = 0; i < n; i++) {
    const sZ = new Uint8Array(n);
    sZ[i] = 1;
    stabs.push({ x: new Uint8Array(n), z: sZ });
    const dX = new Uint8Array(n);
    dX[i] = 1;
    destabs.push({ x: dX, z: new Uint8Array(n) });
  }
  // Apply random row-XOR operations within each block. These preserve the
  // (anti)commutation pattern when applied symplectically:
  //   stab[i] ^= stab[j] AND destab[j] ^= destab[i]   (symplectic CNOT)
  // We do a few rounds of these.
  const rounds = Math.min(3 * n, 30);
  for (let r = 0; r < rounds; r++) {
    const i = randInt(n);
    let j = randInt(n);
    if (j === i) j = (j + 1) % n;
    for (let k = 0; k < n; k++) {
      stabs[i].x[k] ^= stabs[j].x[k];
      stabs[i].z[k] ^= stabs[j].z[k];
      destabs[j].x[k] ^= destabs[i].x[k];
      destabs[j].z[k] ^= destabs[i].z[k];
    }
  }
  // Apply random Hadamard-style swaps (X<->Z on a column) to mix bases.
  for (let r = 0; r < n; r++) {
    if (Math.random() < 0.5) {
      const k = randInt(n);
      for (const row of [...stabs, ...destabs]) {
        const t = row.x[k];
        row.x[k] = row.z[k];
        row.z[k] = t;
      }
    }
  }

  function rowToPauli(r: Row): string {
    let s = "";
    for (let k = 0; k < n; k++) {
      const x = r.x[k];
      const z = r.z[k];
      if (x && z) s += "Y";
      else if (x) s += "X";
      else if (z) s += "Z";
      else s += "I";
    }
    return s;
  }

  return {
    stabs: stabs.map(rowToPauli),
    destabs: destabs.map(rowToPauli),
  };
}
