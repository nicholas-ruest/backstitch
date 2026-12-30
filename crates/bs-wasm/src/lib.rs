//! Typed JSON boundary between the browser and the Rust workspace. No domain logic lives here.
use bs_edit::Command;
use bs_engine::Analysis;
use bs_kernel::Error;
use bs_source::{Kind, Source};
use bs_workspace::Workspace;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct View {
    sources: Vec<Source>,
    analysis: Analysis,
    reading: bs_view::Reading,
    corrections: usize,
    redoable: usize,
    handoff: String,
    saved: String,
}

fn view(w: &Workspace) -> Result<String, Error> {
    let analysis = w.analysis()?;
    let v = View {
        sources: w.sources().to_vec(),
        reading: bs_view::reading(&analysis),
        redoable: w.redoable(),
        handoff: bs_handoff::render(&analysis),
        corrections: w.log().len(),
        saved: w.export()?,
        analysis,
    };
    serde_json::to_string(&v).map_err(|e| Error::Malformed(e.to_string()))
}

/// Browser session holding the accepted workspace.
#[wasm_bindgen]
#[derive(Default)]
pub struct Session {
    workspace: Workspace,
}

impl Session {
    fn add_inner(&mut self, name: &str, kind: &str, content: &str) -> Result<String, Error> {
        let kind: Kind = serde_json::from_value(serde_json::Value::String(kind.into()))
            .map_err(|e| Error::Malformed(e.to_string()))?;
        self.workspace.add_source(Source {
            name: name.into(),
            kind,
            content: content.into(),
        })?;
        view(&self.workspace)
    }
    fn apply_inner(&mut self, command: &str) -> Result<String, Error> {
        let command: Command =
            serde_json::from_str(command).map_err(|e| Error::Malformed(e.to_string()))?;
        self.workspace.apply(command)?;
        view(&self.workspace)
    }
}

#[allow(clippy::needless_pass_by_value)]
fn js(e: Error) -> JsError {
    JsError::new(&e.to_string())
}

#[wasm_bindgen]
impl Session {
    /// Empty session.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Session {
        Session::default()
    }
    /// Current view.
    pub fn view(&self) -> Result<String, JsError> {
        view(&self.workspace).map_err(js)
    }
    /// Admit a source.
    pub fn add_source(&mut self, name: &str, kind: &str, content: &str) -> Result<String, JsError> {
        self.add_inner(name, kind, content).map_err(js)
    }
    /// Apply a correction command.
    pub fn apply(&mut self, command: &str) -> Result<String, JsError> {
        self.apply_inner(command).map_err(js)
    }
    /// Undo the newest correction.
    pub fn undo(&mut self) -> Result<String, JsError> {
        self.workspace
            .undo()
            .and_then(|()| view(&self.workspace))
            .map_err(js)
    }
    /// Reapply the last undone correction.
    pub fn redo(&mut self) -> Result<String, JsError> {
        self.workspace
            .redo()
            .and_then(|()| view(&self.workspace))
            .map_err(js)
    }
    /// Replace the workspace with a verified export.
    pub fn restore(&mut self, saved: &str) -> Result<String, JsError> {
        self.workspace = Workspace::import(saved).map_err(js)?;
        self.view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejected_input_keeps_accepted_view() {
        let mut s = Session::default();
        let ok = s.add_inner("n", "notes", "Decided: use R2").unwrap();
        assert!(s.add_inner("x", "exe", "a").is_err());
        assert!(s.apply_inner("{\"type\":\"nope\"}").is_err());
        assert_eq!(view(&s.workspace).unwrap(), ok);
    }
}
