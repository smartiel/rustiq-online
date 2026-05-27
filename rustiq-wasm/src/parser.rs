//! Pauli string parser shared by every wrapper entry point.
//!
//! Accepted format (one string per line / per slice element):
//!     [+-]?[IXYZ]+
//! All strings in a batch must have equal length. Errors carry the index of
//! the offending input plus a human-readable reason so that the JS layer can
//! surface them as exceptions.

use std::fmt;

#[derive(Debug)]
pub struct ParsedPauli {
    /// `true` for negative phase, `false` for positive.
    pub phase: bool,
    /// Pauli body (only `I`/`X`/`Y`/`Z`, length == n_qubits).
    pub body: String,
}

#[derive(Debug)]
pub struct ParseError {
    pub index: usize,
    pub reason: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pauli string at index {}: {}", self.index, self.reason)
    }
}

impl std::error::Error for ParseError {}

/// Parse a single Pauli string, stripping an optional leading `+`/`-` sign.
fn parse_one(raw: &str, index: usize) -> Result<ParsedPauli, ParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseError {
            index,
            reason: "empty string".to_string(),
        });
    }
    let (phase, body): (bool, &str) = match trimmed.as_bytes()[0] {
        b'+' => (false, &trimmed[1..]),
        b'-' => (true, &trimmed[1..]),
        _ => (false, trimmed),
    };
    if body.is_empty() {
        return Err(ParseError {
            index,
            reason: "no Pauli characters after sign".to_string(),
        });
    }
    for (i, c) in body.chars().enumerate() {
        if !matches!(c, 'I' | 'X' | 'Y' | 'Z') {
            return Err(ParseError {
                index,
                reason: format!(
                    "invalid character {:?} at position {} (expected one of I,X,Y,Z)",
                    c, i
                ),
            });
        }
    }
    Ok(ParsedPauli {
        phase,
        body: body.to_string(),
    })
}

/// Parse a list of Pauli strings, enforcing equal length across the batch.
/// Returns the parsed entries together with the inferred qubit count.
pub fn parse_paulis(strings: &[String]) -> Result<(usize, Vec<ParsedPauli>), ParseError> {
    if strings.is_empty() {
        return Ok((0, Vec::new()));
    }
    let mut out = Vec::with_capacity(strings.len());
    let first = parse_one(&strings[0], 0)?;
    let n = first.body.len();
    out.push(first);
    for (i, raw) in strings.iter().enumerate().skip(1) {
        let parsed = parse_one(raw, i)?;
        if parsed.body.len() != n {
            return Err(ParseError {
                index: i,
                reason: format!(
                    "length {} does not match expected length {} (from index 0)",
                    parsed.body.len(),
                    n
                ),
            });
        }
        out.push(parsed);
    }
    Ok((n, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_signed_and_unsigned() {
        let inputs = vec!["+XZ".to_string(), "-YI".to_string(), "II".to_string()];
        let (n, parsed) = parse_paulis(&inputs).unwrap();
        assert_eq!(n, 2);
        assert_eq!(parsed.len(), 3);
        assert!(!parsed[0].phase);
        assert_eq!(parsed[0].body, "XZ");
        assert!(parsed[1].phase);
        assert_eq!(parsed[1].body, "YI");
    }

    #[test]
    fn rejects_mixed_lengths() {
        let inputs = vec!["XY".to_string(), "Z".to_string()];
        let err = parse_paulis(&inputs).unwrap_err();
        assert_eq!(err.index, 1);
    }

    #[test]
    fn rejects_invalid_chars() {
        let inputs = vec!["XQ".to_string()];
        let err = parse_paulis(&inputs).unwrap_err();
        assert_eq!(err.index, 0);
        assert!(err.reason.contains("invalid character"));
    }

    #[test]
    fn rejects_empty_string() {
        let inputs = vec!["".to_string()];
        let err = parse_paulis(&inputs).unwrap_err();
        assert_eq!(err.index, 0);
    }

    #[test]
    fn accepts_empty_batch() {
        let (n, parsed) = parse_paulis(&[]).unwrap();
        assert_eq!(n, 0);
        assert!(parsed.is_empty());
    }
}
