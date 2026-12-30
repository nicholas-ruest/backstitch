// Shape of the JSON returned by the Rust session. Checked against a Rust-generated sample.
export interface Id { source: number; line: number }
export type Status = 'current' | 'superseded' | 'contested';
export interface Passage { id: Id; speaker: string | null; at: number | null; text: string }
export interface Mention { id: Id; source: string; speaker: string | null; text: string }
export interface Decision {
  id: Id; source: string; speaker: string | null; text: string; topic: string; act: 'decide' | 'revise';
  origin: 'observed' | 'inferred' | 'user' | 'synthetic'; status: Status; mentions: Mention[]; position: number; certain: boolean;
}
export interface View {
  sources: { name: string; kind: string; content: string }[];
  analysis: { decisions: Decision[]; passages: Passage[] };
  reading: {
    margins: { id: Id; decision: number; note: string; status: Status }[];
    threads: { topic: string; standing: string; steps: { decision: number; link: string; certain: boolean }[] }[];
    settle: { topic: string; first: number; second: number; remaining: number }[];
    questions: { text: string; decision: number | null; missing: string | null }[];
  };
  corrections: number; redoable: number; handoff: string; saved: string;
}
