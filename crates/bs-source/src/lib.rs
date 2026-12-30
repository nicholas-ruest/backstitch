//! Source context: the registry aggregate. A source is immutable once admitted.
use bs_kernel::{Error, MAX_SOURCES, MAX_SOURCE_BYTES};
use bs_provenance::digest;
use serde::{Deserialize, Serialize};

/// Input dialect. Controls which ingest adapter runs and how much line order is trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Curated notes. Line order is weak evidence: summaries regroup things.
    Notes,
    /// Chat export. Line order is arrival order.
    Chat,
    /// WebVTT transcript.
    Vtt,
    /// HTML export of a notes page.
    Html,
}

/// An admitted source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// User-visible name.
    pub name: String,
    /// Dialect.
    pub kind: Kind,
    /// Raw content as imported.
    pub content: String,
}

/// Admit a source into the registry, keeping the registry unchanged on failure.
pub fn admit(registry: &mut Vec<Source>, source: Source) -> Result<(), Error> {
    if registry.len() >= MAX_SOURCES {
        return Err(Error::TooLarge(format!("more than {MAX_SOURCES} sources")));
    }
    if source.content.len() > MAX_SOURCE_BYTES {
        return Err(Error::TooLarge(format!(
            "{} exceeds {MAX_SOURCE_BYTES} bytes",
            source.name
        )));
    }
    if source.name.trim().is_empty() || source.content.trim().is_empty() {
        return Err(Error::Malformed("a source needs a name and content".into()));
    }
    if source.content.contains('\0') {
        return Err(Error::Malformed(format!(
            "{} contains binary data",
            source.name
        )));
    }
    if registry.iter().any(|s| s.content == source.content) {
        return Err(Error::Rejected(format!(
            "{} duplicates an existing source",
            source.name
        )));
    }
    registry.push(source);
    Ok(())
}

/// Digest over all sources in order; the root of the receipt chain.
pub fn registry_digest(registry: &[Source]) -> String {
    let parts: Vec<&[u8]> = registry
        .iter()
        .flat_map(|s| [s.name.as_bytes(), s.content.as_bytes()])
        .collect();
    digest(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(c: &str) -> Source {
        Source {
            name: "n".into(),
            kind: Kind::Notes,
            content: c.into(),
        }
    }
    #[test]
    fn rejects_without_mutating() {
        let mut r = vec![];
        admit(&mut r, s("a")).unwrap();
        for bad in ["a", "", "x\0", &"y".repeat(MAX_SOURCE_BYTES + 1)] {
            assert!(admit(&mut r, s(bad)).is_err());
            assert_eq!(r.len(), 1);
        }
    }
    #[test]
    fn digest_tracks_content() {
        assert_ne!(registry_digest(&[s("a")]), registry_digest(&[s("b")]));
    }
}
