//! Workspace context: the consistency boundary. Every mutation is validated on a copy and
//! swapped in only if analysis succeeds.
use bs_edit::Command;
use bs_engine::{analyze, Analysis};
use bs_kernel::Error;
use bs_provenance::{append, verify, Link};
use bs_source::{admit, registry_digest, Source};
use serde::{Deserialize, Serialize};

const SCHEMA: &str = "backstitch/1";
const MAX_IMPORT: usize = 2 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    schema: String,
    sources: Vec<Source>,
    log: Vec<Command>,
    receipts: Vec<Link>,
}

/// The accepted state.
#[derive(Debug, Clone, Default)]
pub struct Workspace {
    sources: Vec<Source>,
    log: Vec<Command>,
    receipts: Vec<Link>,
    redo: Vec<Command>,
}

fn chain(sources: &[Source], log: &[Command]) -> Result<Vec<Link>, Error> {
    let root = registry_digest(sources);
    let mut out = Vec::new();
    append(&root, &mut out, format!("sources {root}"));
    for c in log {
        append(
            &root,
            &mut out,
            serde_json::to_string(c).map_err(|e| Error::Malformed(e.to_string()))?,
        );
    }
    Ok(out)
}

impl Workspace {
    /// Admitted sources.
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }
    /// Accepted corrections.
    pub fn log(&self) -> &[Command] {
        &self.log
    }
    /// Analysis of the accepted state.
    pub fn analysis(&self) -> Result<Analysis, Error> {
        analyze(&self.sources, &self.log)
    }
    /// Admit a source.
    pub fn add_source(&mut self, source: Source) -> Result<(), Error> {
        let mut next = self.sources.clone();
        admit(&mut next, source)?;
        analyze(&next, &self.log)?;
        self.receipts = chain(&next, &self.log)?;
        self.sources = next;
        Ok(())
    }
    /// Apply one correction.
    pub fn apply(&mut self, command: Command) -> Result<(), Error> {
        self.commit(command)?;
        self.redo.clear();
        Ok(())
    }
    /// Number of undone corrections that can be reapplied.
    pub fn redoable(&self) -> usize {
        self.redo.len()
    }
    /// Reapply the most recently undone correction.
    pub fn redo(&mut self) -> Result<(), Error> {
        let command = self
            .redo
            .last()
            .cloned()
            .ok_or_else(|| Error::Rejected("nothing to redo".into()))?;
        self.commit(command)?;
        self.redo.pop();
        Ok(())
    }
    fn commit(&mut self, command: Command) -> Result<(), Error> {
        let mut next = self.log.clone();
        next.push(command);
        analyze(&self.sources, &next)?;
        self.receipts = chain(&self.sources, &next)?;
        self.log = next;
        Ok(())
    }
    /// Remove the newest correction.
    pub fn undo(&mut self) -> Result<(), Error> {
        if self.log.is_empty() {
            return Err(Error::Rejected("nothing to undo".into()));
        }
        let mut next = self.log.clone();
        let undone = next.pop();
        analyze(&self.sources, &next)?;
        self.receipts = chain(&self.sources, &next)?;
        self.redo.extend(undone);
        self.log = next;
        Ok(())
    }
    /// Portable JSON.
    pub fn export(&self) -> Result<String, Error> {
        serde_json::to_string_pretty(&Saved {
            schema: SCHEMA.into(),
            sources: self.sources.clone(),
            log: self.log.clone(),
            receipts: self.receipts.clone(),
        })
        .map_err(|e| Error::Malformed(e.to_string()))
    }
    /// Parse and fully verify an export. Returns a new workspace; the caller's is untouched on error.
    pub fn import(text: &str) -> Result<Self, Error> {
        if text.len() > MAX_IMPORT {
            return Err(Error::TooLarge("import larger than 2 MiB".into()));
        }
        let saved: Saved =
            serde_json::from_str(text).map_err(|e| Error::Malformed(e.to_string()))?;
        if saved.schema != SCHEMA {
            return Err(Error::Rejected(format!(
                "unsupported schema {}",
                saved.schema
            )));
        }
        let mut sources = Vec::new();
        for s in saved.sources {
            admit(&mut sources, s)?;
        }
        verify(&registry_digest(&sources), &saved.receipts)?;
        if saved.receipts != chain(&sources, &saved.log)? {
            return Err(Error::Rejected(
                "receipts do not match the correction log".into(),
            ));
        }
        analyze(&sources, &saved.log)?;
        Ok(Self {
            sources,
            log: saved.log,
            receipts: saved.receipts,
            redo: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_kernel::UtteranceId;
    use bs_source::Kind;
    fn ws() -> Workspace {
        let mut w = Workspace::default();
        w.add_source(Source {
            name: "n".into(),
            kind: Kind::Notes,
            content: "Decided: use sqlite\nDecided: use postgres instead of sqlite".into(),
        })
        .unwrap();
        w.apply(Command::Dismiss {
            id: UtteranceId { source: 0, line: 1 },
        })
        .unwrap();
        w
    }
    #[test]
    fn roundtrip_then_tamper() {
        let w = ws();
        let text = w.export().unwrap();
        assert_eq!(
            Workspace::import(&text).unwrap().analysis().unwrap(),
            w.analysis().unwrap()
        );
        assert!(Workspace::import(&text.replace("use sqlite", "use mysql")).is_err());
    }
    #[test]
    fn failed_apply_keeps_state_and_undo_restores() {
        let mut w = ws();
        let before = w.export().unwrap();
        assert!(w
            .apply(Command::Dismiss {
                id: UtteranceId { source: 3, line: 1 }
            })
            .is_err());
        assert_eq!(w.export().unwrap(), before);
        w.undo().unwrap();
        assert!(w.log().is_empty());
        w.redo().unwrap();
        assert_eq!(w.export().unwrap(), before);
        w.undo().unwrap();
        assert!(w.undo().is_err());
    }
}
