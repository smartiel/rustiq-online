//! Hand-rolled QASM 2.0 -> CliffordCircuit parser.
//!
//! Accepts a strict, line-oriented subset of QASM 2.0:
//!   * Optional `OPENQASM 2.0;` and `include "qelib1.inc";` preamble (skipped).
//!   * Exactly one `qreg q[N];` declaration (the register name is captured).
//!   * Optional `creg <name>[N];` declarations (silently skipped — classical
//!     state never reaches the synthesis core).
//!   * `barrier ...;` is silently skipped (purely structural).
//!   * Single-qubit Clifford gates: `h`, `s`, `sdg`, `sx`, `sxdg`, `x`, `y`,
//!     `z`, `id`. The basis gates `x`, `y`, `z` are NOT in rustiq-core's
//!     CliffordGate enum so we lower them on the fly:
//!         x = SqrtX · SqrtX
//!         z = S · S
//!         y = Z · X = S · S · SqrtX · SqrtX
//!         id = (no gates emitted)
//!   * Two-qubit Clifford gates: `cx`, `cz`.
//!
//! Anything else (`rz`, `t`, `u3`, `measure`, `reset`, `if`, `gate` defs,
//! parametric gates, multiple `qreg`s, indices outside `[0, N)`) yields a
//! `ParseError` whose message includes the 1-based source line number.
//!
//! No external parser crate is used, by design (wasm size). The tokenizer
//! splits each line on whitespace, commas, and semicolons after stripping
//! `// ...` comments.

use std::fmt;

use rustiq_core::structures::{CliffordCircuit, CliffordGate};

#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub reason: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "QASM line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ParseError {}

fn err(line: usize, reason: impl Into<String>) -> ParseError {
    ParseError {
        line,
        reason: reason.into(),
    }
}

/// Parse a `q[i]` style operand. The bracketed integer must be in `[0, n)`
/// and the register name must equal `qreg_name`.
fn parse_qubit(token: &str, qreg_name: &str, n: usize, line: usize) -> Result<usize, ParseError> {
    let open = token
        .find('[')
        .ok_or_else(|| err(line, format!("expected qubit operand `<reg>[i]`, got {:?}", token)))?;
    let close = token
        .rfind(']')
        .ok_or_else(|| err(line, format!("expected closing `]` in operand {:?}", token)))?;
    if close <= open + 1 || close + 1 != token.len() {
        return Err(err(
            line,
            format!("malformed qubit operand {:?}", token),
        ));
    }
    let name = &token[..open];
    let idx_str = &token[open + 1..close];
    if name != qreg_name {
        return Err(err(
            line,
            format!(
                "operand uses unknown register {:?}; only {:?} is declared",
                name, qreg_name
            ),
        ));
    }
    let idx: usize = idx_str
        .parse()
        .map_err(|_| err(line, format!("qubit index {:?} is not a non-negative integer", idx_str)))?;
    if idx >= n {
        return Err(err(
            line,
            format!(
                "qubit index {} out of range for {}[{}]",
                idx, qreg_name, n
            ),
        ));
    }
    Ok(idx)
}

/// Strip a `// ...` line comment, returning the prefix.
fn strip_comment(s: &str) -> &str {
    match s.find("//") {
        Some(i) => &s[..i],
        None => s,
    }
}

/// Split a (comment-free) statement into tokens by treating commas, semicolons,
/// and ASCII whitespace as separators. The `;` is therefore not present in any
/// returned token; callers verify it elsewhere.
fn tokenize(line: &str) -> Vec<&str> {
    line.split(|c: char| c == ',' || c == ';' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty())
        .collect()
}

/// True if the line (post-comment-strip) ends with a `;` (after trimming).
/// QASM statements are terminated by `;`. We require it for any line we treat
/// as a statement.
fn line_terminated(no_comment: &str) -> bool {
    no_comment.trim_end().ends_with(';')
}

/// Parse a QASM 2.0 program into a [`CliffordCircuit`].
///
/// Returns the circuit on success; otherwise a [`ParseError`] carrying the
/// 1-based line number where parsing failed. This routine is pure-Rust and
/// host-testable; the wasm shim wraps the error in a `JsError`.
pub fn parse_qasm(source: &str) -> Result<CliffordCircuit, ParseError> {
    let mut qreg_name: Option<String> = None;
    let mut nqbits: Option<usize> = None;
    let mut circuit_gates: Vec<CliffordGate> = Vec::new();
    let mut saw_openqasm = false;

    for (idx, raw_line) in source.split('\n').enumerate() {
        let line_no = idx + 1;
        let no_comment = strip_comment(raw_line);
        let stripped = no_comment.trim();
        if stripped.is_empty() {
            continue;
        }

        // Statements must end in `;` (we don't try to split across newlines).
        if !line_terminated(no_comment) {
            return Err(err(
                line_no,
                "statement is missing terminating `;`".to_string(),
            ));
        }

        let tokens = tokenize(no_comment);
        if tokens.is_empty() {
            continue;
        }
        let head = tokens[0];

        match head {
            "OPENQASM" => {
                if tokens.len() != 2 {
                    return Err(err(line_no, "expected `OPENQASM <version>;`"));
                }
                if tokens[1] != "2.0" {
                    return Err(err(
                        line_no,
                        format!("unsupported OPENQASM version {:?} (only 2.0)", tokens[1]),
                    ));
                }
                saw_openqasm = true;
            }
            "include" => {
                // Accept any include — qelib1.inc is the only meaningful one.
                let _ = saw_openqasm; // silence unused
            }
            "qreg" => {
                if qreg_name.is_some() {
                    return Err(err(line_no, "multiple `qreg` declarations are not supported"));
                }
                if tokens.len() != 2 {
                    return Err(err(line_no, "expected `qreg <name>[N];`"));
                }
                let body = tokens[1];
                let open = body.find('[').ok_or_else(|| {
                    err(line_no, "qreg declaration missing `[`")
                })?;
                let close = body.rfind(']').ok_or_else(|| {
                    err(line_no, "qreg declaration missing `]`")
                })?;
                if close <= open + 1 || close + 1 != body.len() {
                    return Err(err(line_no, "malformed qreg declaration"));
                }
                let name = &body[..open];
                if name.is_empty() {
                    return Err(err(line_no, "qreg has empty name"));
                }
                let n: usize = body[open + 1..close]
                    .parse()
                    .map_err(|_| err(line_no, "qreg size is not a non-negative integer"))?;
                if n == 0 {
                    return Err(err(line_no, "qreg size must be >= 1"));
                }
                qreg_name = Some(name.to_string());
                nqbits = Some(n);
            }
            "creg" => {
                // Silently skip classical registers — they don't participate
                // in Clifford synthesis.
            }
            "barrier" => {
                // Silently skip — purely structural directive.
            }
            "measure" | "reset" | "if" | "gate" | "opaque" => {
                return Err(err(
                    line_no,
                    format!("statement `{}` is not supported", head),
                ));
            }
            other => {
                // Anything else must be a gate call. Reject parametric forms
                // (anything containing `(`) and any non-Clifford basis gate.
                if other.contains('(') {
                    let name = other.split('(').next().unwrap_or(other);
                    return Err(err(
                        line_no,
                        format!(
                            "parametric gate `{}` is not in the Clifford set; \
                             only h, s, sdg, sx, sxdg, x, y, z, id, cx, cz are accepted",
                            name
                        ),
                    ));
                }

                let n = nqbits.ok_or_else(|| {
                    err(
                        line_no,
                        "gate call before any `qreg q[N];` declaration",
                    )
                })?;
                let qreg = qreg_name.as_deref().unwrap();

                match other {
                    // Single-qubit gates.
                    "h" | "s" | "sdg" | "sx" | "sxdg" | "x" | "y" | "z" | "id" => {
                        if tokens.len() != 2 {
                            return Err(err(
                                line_no,
                                format!("`{}` takes exactly one qubit operand", other),
                            ));
                        }
                        let q = parse_qubit(tokens[1], qreg, n, line_no)?;
                        match other {
                            "h" => circuit_gates.push(CliffordGate::H(q)),
                            "s" => circuit_gates.push(CliffordGate::S(q)),
                            "sdg" => circuit_gates.push(CliffordGate::Sd(q)),
                            "sx" => circuit_gates.push(CliffordGate::SqrtX(q)),
                            "sxdg" => circuit_gates.push(CliffordGate::SqrtXd(q)),
                            // x = SqrtX · SqrtX
                            "x" => {
                                circuit_gates.push(CliffordGate::SqrtX(q));
                                circuit_gates.push(CliffordGate::SqrtX(q));
                            }
                            // z = S · S
                            "z" => {
                                circuit_gates.push(CliffordGate::S(q));
                                circuit_gates.push(CliffordGate::S(q));
                            }
                            // y = Z · X = S · S · SqrtX · SqrtX (up to global phase)
                            "y" => {
                                circuit_gates.push(CliffordGate::S(q));
                                circuit_gates.push(CliffordGate::S(q));
                                circuit_gates.push(CliffordGate::SqrtX(q));
                                circuit_gates.push(CliffordGate::SqrtX(q));
                            }
                            "id" => { /* no gates emitted */ }
                            _ => unreachable!(),
                        }
                    }
                    // Two-qubit gates.
                    "cx" | "cz" => {
                        if tokens.len() != 3 {
                            return Err(err(
                                line_no,
                                format!("`{}` takes exactly two qubit operands", other),
                            ));
                        }
                        let i = parse_qubit(tokens[1], qreg, n, line_no)?;
                        let j = parse_qubit(tokens[2], qreg, n, line_no)?;
                        if i == j {
                            return Err(err(
                                line_no,
                                format!("`{}` operands must differ (got both = {})", other, i),
                            ));
                        }
                        match other {
                            "cx" => circuit_gates.push(CliffordGate::CNOT(i, j)),
                            "cz" => circuit_gates.push(CliffordGate::CZ(i, j)),
                            _ => unreachable!(),
                        }
                    }
                    _ => {
                        return Err(err(
                            line_no,
                            format!(
                                "gate `{}` is not in the Clifford set; \
                                 only h, s, sdg, sx, sxdg, x, y, z, id, cx, cz are accepted",
                                other
                            ),
                        ));
                    }
                }
            }
        }
    }

    let n = nqbits.ok_or_else(|| ParseError {
        line: 0,
        reason: "no `qreg q[N];` declaration found".to_string(),
    })?;

    Ok(CliffordCircuit {
        nqbits: n,
        gates: circuit_gates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bell_pair() {
        let src = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[2];\nh q[0];\ncx q[0],q[1];\n";
        let c = parse_qasm(src).unwrap();
        assert_eq!(c.nqbits, 2);
        assert_eq!(c.gates.len(), 2);
    }

    #[test]
    fn rejects_rz() {
        let src = "qreg q[1];\nrz(0.5) q[0];\n";
        let e = parse_qasm(src).unwrap_err();
        assert!(format!("{}", e).contains("line 2"));
        assert!(format!("{}", e).contains("rz"));
    }

    #[test]
    fn xyz_lowering() {
        let src = "qreg q[1];\nx q[0];\ny q[0];\nz q[0];\nid q[0];\n";
        let c = parse_qasm(src).unwrap();
        // x: 2 gates, y: 4, z: 2, id: 0 -> 8 total
        assert_eq!(c.gates.len(), 8);
    }

    #[test]
    fn rejects_missing_qreg() {
        let src = "h q[0];\n";
        let e = parse_qasm(src).unwrap_err();
        assert!(format!("{}", e).contains("qreg"));
    }

    #[test]
    fn rejects_oob_index() {
        let src = "qreg q[2];\nh q[5];\n";
        let e = parse_qasm(src).unwrap_err();
        assert!(format!("{}", e).contains("out of range"));
    }

    #[test]
    fn rejects_multiple_qregs() {
        let src = "qreg q[1];\nqreg r[1];\n";
        let e = parse_qasm(src).unwrap_err();
        assert!(format!("{}", e).contains("multiple"));
    }

    #[test]
    fn skips_creg_and_barrier_and_comments() {
        let src = "// hello\nOPENQASM 2.0;\nqreg q[2];\ncreg c[2];\nbarrier q[0],q[1];\nh q[0];\n";
        let c = parse_qasm(src).unwrap();
        assert_eq!(c.gates.len(), 1);
    }
}
