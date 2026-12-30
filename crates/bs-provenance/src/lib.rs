//! Provenance: content digests and a hash-chained edit log, using Ruvnet `rvf-crypto` SHAKE-256.
use bs_kernel::Error;
use rvf_crypto::hash::shake256_256;
use serde::{Deserialize, Serialize};

/// Hex digest of length-prefixed parts, so that part boundaries cannot collide.
pub fn digest(parts: &[&[u8]]) -> String {
    let mut buf = Vec::new();
    for p in parts {
        buf.extend_from_slice(&(p.len() as u64).to_le_bytes());
        buf.extend_from_slice(p);
    }
    shake256_256(&buf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One link in the chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// Serialized event.
    pub event: String,
    /// Digest of the previous link and this event.
    pub hash: String,
}

/// Append an event to the chain rooted at `root`.
pub fn append(root: &str, chain: &mut Vec<Link>, event: String) {
    let prev = chain.last().map_or(root, |l| l.hash.as_str());
    let hash = digest(&[prev.as_bytes(), event.as_bytes()]);
    chain.push(Link { event, hash });
}

/// Verify every link; fails on the first edit, reorder or deletion in the middle.
pub fn verify(root: &str, chain: &[Link]) -> Result<(), Error> {
    let mut prev = root.to_string();
    for (i, l) in chain.iter().enumerate() {
        if digest(&[prev.as_bytes(), l.event.as_bytes()]) != l.hash {
            return Err(Error::Rejected(format!(
                "receipt chain broken at entry {}",
                i + 1
            )));
        }
        prev.clone_from(&l.hash);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_matter() {
        assert_ne!(digest(&[b"ab", b"c"]), digest(&[b"a", b"bc"]));
    }
    #[test]
    fn tamper_is_detected() {
        let mut c = vec![];
        append("r", &mut c, "a".into());
        append("r", &mut c, "b".into());
        assert!(verify("r", &c).is_ok());
        c[0].event = "z".into();
        assert!(verify("r", &c).is_err());
        assert!(verify("other", &c).is_err());
    }
}
