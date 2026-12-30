import './style.css';
import init, { Session } from './wasm/backstitch';
import { clock, escapeHtml as h, excerpt, key, kindFromName, USER_SOURCE } from './present';
import { SAMPLE } from './sample';
import type { Decision, Id, View } from './types';

const STORE = 'backstitch.workspace.v1';
const app = document.querySelector<HTMLDivElement>('#app') as HTMLDivElement;
let session: Session;
let view: View;
let selected: Id | null = null;
let pane: 'transcript' | 'timeline' = 'transcript';
let notice: { tone: 'error' | 'done'; text: string } | null = null;
let adding = false;
let sheetOpen = false;
const narrow = () => window.matchMedia('(max-width: 899px)').matches;

const parse = (json: string): View => JSON.parse(json) as View;
const same = (a: Id, b: Id | null) => !!b && a.source === b.source && a.line === b.line;
const decisionAt = (id: Id | null): number =>
  view.analysis.decisions.findIndex((d) => d.mentions.some((m) => same(m.id, id)));

function persist(): void {
  try {
    if (view.sources.length) localStorage.setItem(STORE, view.saved);
    else localStorage.removeItem(STORE);
  } catch {
    notice = { tone: 'error', text: 'This browser would not save the desk. Export a copy before closing.' };
  }
}

/** Run one Rust operation. On failure the accepted view stays exactly as it was. */
function act(operation: () => string, done: string): boolean {
  try {
    view = parse(operation());
    notice = { tone: 'done', text: done };
    persist();
    render();
    return true;
  } catch (error) {
    notice = { tone: 'error', text: `Nothing changed. ${error instanceof Error ? error.message : String(error)}` };
    render();
    return false;
  }
}

const command = (value: object, done: string) => act(() => session.apply(JSON.stringify(value)), done);

/** Open on the question waiting for an answer, so its quoted source is highlighted at once. */
function opening(): Id | null {
  const open = view.reading.settle[0];
  const waiting = open ? view.analysis.decisions[open.first] : undefined;
  if (waiting) return waiting.id;
  return [...view.analysis.decisions].sort((a, b) => b.mentions.length - a.mentions.length || Number(b.status === 'current') - Number(a.status === 'current'))[0]?.id ?? null;
}

function loadSample(): void {
  session = new Session();
  for (const s of SAMPLE) view = parse(session.add_source(s.name, s.kind, s.content));
  selected = opening();
  sheetOpen = false;
}

const statusWord = { current: 'Current', superseded: 'Replaced', contested: 'Unconfirmed' } as const;

function transcript(): string {
  if (!view.sources.length) {
    return `<div class="empty"><h2>An empty desk</h2>
      <p>Add the chat, notes or call transcript from a handoff. Each decision found will be tied to its line.</p>
      <p class="row"><button class="primary" data-do="add">Add a transcript</button><button data-do="sample">Open the sample</button></p></div>`;
  }
  return view.sources.map((source, index) => {
    const lines = view.analysis.passages.filter((p) => p.id.source === index);
    return `<section class="doc" aria-labelledby="doc-${index}">
      <h2 id="doc-${index}">${h(source.name)} <span>${h(source.kind)}</span></h2>
      <ol>${lines.map((p) => {
        const margin = view.reading.margins.find((m) => same(m.id, p.id));
        const on = same(p.id, selected) || (!!margin && margin.decision === decisionAt(selected));
        return `<li><button class="line${on ? ' on' : ''}${margin ? ` marked ${margin.status}` : ''}" data-line="${key(p.id)}" aria-pressed="${on}">
          <span class="gutter">${clock(p.at) || p.id.line}</span>
          <span class="said">${p.speaker ? `<b>${h(p.speaker)}</b> ` : ''}${h(p.text)}</span>
          ${margin ? `<span class="margin">${h(margin.note)}</span>` : ''}
        </button></li>`;
      }).join('')}</ol></section>`;
  }).join('');
}

function timeline(): string {
  if (!view.sources.length) return '<p class="quiet">Decisions appear here once a transcript is on the desk.</p>';
  if (!view.reading.threads.length) return '<p class="quiet">No line reads as a decision. Select one that is and mark it.</p>';
  const questions = view.reading.questions;
  const choice = (mine: number, other: number) => {
    const d = view.analysis.decisions[mine] as Decision;
    const where = d.mentions[0];
    return `<button class="choice" data-later="${mine}" data-earlier="${other}"><q>${h(d.text)}</q>
      <small>${h(d.source)}${where ? `, line ${where.id.line}` : ''}</small></button>`;
  };
  const settle = view.reading.settle.map((s) => `<fieldset class="settle"><legend><b>${h(s.topic)}</b>: which came later?</legend>
      ${choice(s.first, s.second)}${choice(s.second, s.first)}
      <button class="apart" data-apart="${s.second}">Both stand: they are separate matters</button>
      <p class="quiet">${s.remaining === 1 ? 'One answer settles this.' : `${s.remaining} answers settle this.`} Undo takes an answer back.</p></fieldset>`).join('');
  return `${settle ? `<section aria-labelledby="s"><h2 id="s">Settle it</h2>${settle}</section>` : ''}${questions.length ? `<section class="questions" aria-labelledby="q"><h2 id="q">Check</h2><ul>${questions.map((q, i) =>
      `<li><button data-question="${i}">${h(q.text)}</button></li>`).join('')}</ul></section>` : ''}
    <section aria-labelledby="t"><h2 id="t">Decision timeline</h2>${view.reading.threads.map((t) => `
      <div class="thread"><h3>${h(t.topic)} <span class="${t.standing === 'Settled' ? 'ok' : 'unsettled'}">${h(t.standing)}</span></h3>
      <ol>${t.steps.map((s) => {
        const d = view.analysis.decisions[s.decision] as Decision;
        return `<li class="${s.certain ? '' : 'loose'}">${s.link ? `<span class="link">${h(s.link)}</span>` : ''}
          <button class="step ${d.status}" data-decision="${s.decision}" aria-pressed="${s.decision === decisionAt(selected)}">
          <span class="dot" aria-hidden="true"></span><span>${h(d.text)}</span></button></li>`;
      }).join('')}</ol></div>`).join('')}</section>`;
}

function quoteBlock(id: Id): string {
  const source = view.sources[id.source]?.name ?? 'Added by you';
  const rows = excerpt(view.analysis.passages, id);
  return `<figure><figcaption>${h(source)}${id.source === USER_SOURCE ? '' : `, line ${id.line}`}</figcaption>
    <blockquote>${rows.map((p) => `<p class="${same(p.id, id) ? 'cited' : ''}">${p.speaker ? `<b>${h(p.speaker)}</b> ` : ''}${h(p.text)}</p>`).join('')}</blockquote></figure>`;
}

function detail(): string {
  if (!selected) return '<p class="quiet">Select a line or a decision to see where it came from.</p>';
  const index = decisionAt(selected);
  const d = view.analysis.decisions[index];
  if (!d) {
    const p = view.analysis.passages.find((x) => same(x.id, selected));
    if (!p) return '<p class="quiet">That line is no longer on the desk.</p>';
    return `<p class="eyebrow">Not read as a decision</p>${quoteBlock(p.id)}
      <form data-form="mark"><label for="topic">Topic</label><input id="topic" name="topic" required maxlength="40" autocomplete="off" />
      <button class="primary">Mark as a decision</button></form>`;
  }
  const peers = view.analysis.decisions.map((x, i) => ({ x, i })).filter(({ x, i }) => i !== index && x.topic === d.topic);
  return `<p class="eyebrow"><span class="chip ${d.status}">${statusWord[d.status]}</span> ${h(d.topic)}${d.origin === 'user' ? ' · entered by you' : ''}</p>
    <h2 class="claim">${h(d.text)}</h2>
    ${d.mentions.map((m) => quoteBlock(m.id)).join('')}
    ${peers.length ? `<form data-form="order"><label for="other">Set the order against</label>
      <select id="other" name="other">${peers.map(({ x, i }) => `<option value="${i}">${h(x.text)}</option>`).join('')}</select>
      <span class="row"><button name="when" value="after">This came after</button><button name="when" value="before">This came before</button></span></form>` : ''}
    <details><summary>Correct the reading</summary>
      <form data-form="topic"><label for="move">Move to topic</label><input id="move" name="topic" required maxlength="40" value="${h(d.topic)}" /><button>Move</button></form>
      <button data-do="dismiss">This is not a decision</button></details>`;
}

function supplyForm(): string {
  const missing = view.reading.questions.map((q) => q.missing).filter((m): m is string => !!m);
  if (!missing.length) return '';
  return `<form data-form="supply" class="supply"><label for="supply">You know the ${h(missing[0] ?? '')} decision? Write it in</label>
    <input type="hidden" name="topic" value="${h((missing[0] ?? '').slice(0, 40))}" /><input id="supply" name="text" required maxlength="280" placeholder="What was decided" /><button>Add, marked as yours</button></form>`;
}

function addDialog(): string {
  return `<dialog aria-labelledby="add-title"><form data-form="add">
    <h2 id="add-title">Add a transcript</h2>
    <p class="quiet">It is read on this device and never uploaded.</p>
    <label for="file">File (.txt, .md, .log, .vtt, .html)</label><input id="file" type="file" accept=".txt,.md,.log,.chat,.vtt,.html,.htm" />
    <label for="name">Name</label><input id="name" name="name" maxlength="60" required />
    <label for="kind">Format</label><select id="kind" name="kind"><option value="chat">Chat log</option><option value="notes">Notes</option><option value="vtt">WebVTT transcript</option><option value="html">HTML export</option></select>
    <label for="content">Text</label><textarea id="content" name="content" rows="8" required></textarea>
    <p class="row"><button class="primary">Add to desk</button><button type="button" data-do="close">Cancel</button></p>
    <p class="error" role="alert">${notice?.tone === 'error' ? h(notice.text) : ''}</p>
  </form></dialog>`;
}

function render(): void {
  const focus = (document.activeElement as HTMLElement | null)?.dataset;
  const scroll = [window.scrollY, document.querySelector('.reading')?.scrollTop ?? 0, document.querySelector('.rail')?.scrollTop ?? 0];
  const sample = view.sources.length === 2 && view.sources[0]?.name === SAMPLE[0].name;
  const open = view.reading.questions.length + view.reading.settle.length;
  const off = view.sources.length ? '' : 'disabled';
  app.innerHTML = `<a class="skip" href="#main">Skip to the transcript</a>
  <header><h1><img src="./mark.svg" alt="" width="24" height="24" /> Backstitch</h1>
    <p>Decisions, traced to the line that made them.${sample ? ' <em>Invented sample.</em>' : ''}</p>
    <nav class="actions" aria-label="Desk actions">
      <button data-do="undo" ${view.corrections ? '' : 'disabled'}>Undo</button>
      <button data-do="redo" ${view.redoable ? '' : 'disabled'}>Redo</button>
      <details class="menu"><summary>File</summary><div>
        <button data-do="add">Add a transcript</button>
        <label class="file">Restore a saved desk<input type="file" accept=".json,application/json" data-restore /></label>
        <button data-do="export" ${off}>Save a copy of the desk</button>
        <button data-do="handoff" ${off}>Download the handoff</button>
        <button data-do="clear" ${off}>Clear the desk</button>
      </div></details>
    </nav></header>
  <p class="notice ${notice?.tone ?? ''}" role="status">${h(notice?.text ?? '')}</p>
  <nav class="tabs" aria-label="Show">
    <button data-pane="transcript" aria-pressed="${pane === 'transcript'}">Transcript</button>
    <button data-pane="timeline" aria-pressed="${pane === 'timeline'}">Timeline${open ? ` · ${open} open` : ''}</button></nav>
  <main data-pane-current="${pane}">
    <div class="reading" id="main" tabindex="-1">${transcript()}</div>
    <div class="rail">${timeline()}${supplyForm()}</div>
    <aside class="detail${sheetOpen ? ' open' : ''}" aria-label="Selected passage and decision">
      <button class="close" data-do="shut">Close</button>${detail()}</aside>
  </main>
  <footer>MIT licence. Rule-based reading of English cues; confirm before acting. <a href="https://github.com/nicholas-ruest/backstitch-dream-machine-20261229">Source</a></footer>
  ${addDialog()}`;
  window.scrollTo(0, scroll[0] ?? 0);
  const reading = document.querySelector('.reading');
  const rail = document.querySelector('.rail');
  if (reading) reading.scrollTop = scroll[1] ?? 0;
  if (rail) rail.scrollTop = scroll[2] ?? 0;
  if (adding) document.querySelector('dialog')?.showModal();
  else restoreFocus(focus);
}

function restoreFocus(data: DOMStringMap | undefined): void {
  if (!data) return;
  const [name, value] = Object.entries(data)[0] ?? [];
  if (!name || value === undefined) return;
  const attribute = name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
  document.querySelector<HTMLElement>(`[data-${attribute}="${CSS.escape(value)}"]`)?.focus({ preventScroll: true });
}

function select(id: Id): void {
  selected = id;
  sheetOpen = true;
  notice = null;
  render();
  if (narrow()) {
    // Keep the chosen line visible above the sheet.
    document.querySelector(`[data-line="${key(id)}"]`)?.scrollIntoView({ block: 'start' });
    window.scrollBy(0, -60);
    document.querySelector<HTMLElement>('.detail .close')?.focus({ preventScroll: true });
  }
}

function download(name: string, text: string, type: string): void {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([text], { type }));
  link.download = name;
  link.click();
  URL.revokeObjectURL(link.href);
}

function shut(): void {
  sheetOpen = false;
  render();
  if (selected) document.querySelector<HTMLElement>(`[data-line="${key(selected)}"]`)?.focus();
}

app.addEventListener('click', (event) => {
  const button = (event.target as HTMLElement).closest<HTMLElement>('button');
  if (!button) return;
  const { line, decision, question, later, earlier, apart, pane: next, do: verb } = button.dataset;
  const menu = button.closest<HTMLDetailsElement>('.menu');
  if (menu) {
    menu.open = false;
    menu.querySelector('summary')?.focus();
  }
  if (apart) {
    const d = view.analysis.decisions[Number(apart)];
    if (d) command({ type: 'topic', id: d.id, topic: `${d.topic.slice(0, 30)} (other)` }, 'Kept both, as separate matters. Undo takes it back.');
  } else if (later && earlier) {
    const after = view.analysis.decisions[Number(later)];
    const before = view.analysis.decisions[Number(earlier)];
    if (after && before && command({ type: 'pin', before: before.id, after: after.id }, 'Recorded as your answer. Undo takes it back.')) {
      selected = view.reading.settle.length ? opening() : after.id;
      render();
    }
  } else if (line) {
    const [source, row] = line.split('-').map(Number);
    select({ source: source ?? 0, line: row ?? 0 });
  } else if (decision) {
    const d = view.analysis.decisions[Number(decision)];
    if (d) select(d.id);
  } else if (question) {
    const q = view.reading.questions[Number(question)];
    const d = q && q.decision !== null ? view.analysis.decisions[q.decision] : undefined;
    if (d) select(d.id);
  } else if (next === 'transcript' || next === 'timeline') {
    pane = next;
    render();
  } else if (verb === 'undo') act(() => session.undo(), 'Undone.');
  else if (verb === 'redo') act(() => session.redo(), 'Redone.');
  else if (verb === 'shut') shut();
  else if (verb === 'add') { adding = true; notice = null; render(); }
  else if (verb === 'close') { adding = false; notice = null; render(); }
  else if (verb === 'sample') { loadSample(); persist(); render(); }
  else if (verb === 'clear') {
    if (!window.confirm('Remove every transcript and correction from this browser? Save a copy first if you need one.')) return;
    session = new Session();
    selected = null;
    sheetOpen = false;
    try { localStorage.removeItem(`${STORE}.unverified`); } catch { /* storage blocked */ }
    act(() => session.view(), 'The desk is clear.');
  } else if (verb === 'export') download('backstitch-desk.json', view.saved, 'application/json');
  else if (verb === 'handoff') download('decision-handoff.md', view.handoff, 'text/markdown');
  else if (verb === 'dismiss' && selected) {
    const d = view.analysis.decisions[decisionAt(selected)];
    if (d) command({ type: 'dismiss', id: d.id }, 'Removed from the decisions. Undo brings it back.');
  }
});

app.addEventListener('submit', (event) => {
  event.preventDefault();
  const form = event.target as HTMLFormElement;
  const data = new FormData(form, (event as SubmitEvent).submitter);
  const text = (name: string) => String(data.get(name) ?? '');
  const d = view.analysis.decisions[decisionAt(selected)];
  if (form.dataset.form === 'add') {
    const fields = { name: text('name'), kind: text('kind'), content: text('content') };
    const dialog = form.closest('dialog');
    try {
      view = parse(session.add_source(fields.name, fields.kind, fields.content));
      adding = false;
      notice = { tone: 'done', text: `Added ${fields.name}.` };
      persist();
      render();
    } catch (error) {
      // Keep the typed text on screen so it can be fixed.
      const out = dialog?.querySelector('.error');
      if (out) out.textContent = `Nothing changed. ${error instanceof Error ? error.message : String(error)}`;
    }
  } else if (form.dataset.form === 'order' && d) {
    const other = view.analysis.decisions[Number(text('other'))];
    if (!other) return;
    const [before, after] = text('when') === 'after' ? [other.id, d.id] : [d.id, other.id];
    command({ type: 'pin', before, after }, 'Order set by you. Undo restores the previous reading.');
  } else if (form.dataset.form === 'topic' && d) command({ type: 'topic', id: d.id, topic: text('topic') }, 'Moved.');
  else if (form.dataset.form === 'mark' && selected) command({ type: 'mark', id: selected, topic: text('topic') }, 'Marked as a decision.');
  else if (form.dataset.form === 'supply') command({ type: 'supply', text: text('text'), topic: text('topic') }, 'Added and marked as entered by you.');
});

app.addEventListener('change', async (event) => {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  if (file.size > 2 * 1024 * 1024) {
    notice = { tone: 'error', text: 'Nothing changed. That file is larger than 2 MiB.' };
    adding = false;
    render();
    return;
  }
  const text = await file.text();
  if (input.hasAttribute('data-restore')) {
    if (act(() => session.restore(text), 'Desk restored and receipts verified.')) {
      selected = opening();
      render();
    }
    input.value = '';
  } else if (input.id === 'file') {
    const form = input.form as HTMLFormElement;
    (form.elements.namedItem('name') as HTMLInputElement).value = file.name.slice(0, 60);
    (form.elements.namedItem('kind') as HTMLSelectElement).value = kindFromName(file.name);
    (form.elements.namedItem('content') as HTMLTextAreaElement).value = text;
  }
});

document.addEventListener('click', (event) => {
  const menu = document.querySelector<HTMLDetailsElement>('.menu');
  if (menu?.open && !menu.contains(event.target as Node)) menu.open = false;
});

document.addEventListener('keydown', (event) => {
  if (event.key !== 'Escape') return;
  const menu = document.querySelector<HTMLDetailsElement>('.menu');
  if (menu?.open) {
    menu.open = false;
    menu.querySelector('summary')?.focus();
    return;
  }
  if (adding) { adding = false; notice = null; render(); }
  else if (sheetOpen && narrow()) shut();
});

async function start(): Promise<void> {
  await init();
  let saved: string | null = null;
  try { saved = localStorage.getItem(STORE); } catch { /* storage blocked: start with the sample */ }
  if (saved) {
    try {
      session = new Session();
      view = parse(session.restore(saved));
      selected = opening();
    } catch (error) {
      loadSample();
      try { localStorage.setItem(`${STORE}.unverified`, saved); } catch { /* nothing more to do */ }
      notice = { tone: 'error', text: `The saved desk could not be verified, so the sample is shown and the old copy was set aside in this browser. ${error instanceof Error ? error.message : ''}` };
    }
  } else loadSample();
  render();
  if (!narrow() && selected) document.querySelector(`[data-line="${key(selected)}"]`)?.scrollIntoView({ block: 'nearest' });
}

start().catch((error: unknown) => {
  app.innerHTML = `<div class="boot" role="alert"><h1>Backstitch could not start</h1><p>The WebAssembly core did not load, and there is no fallback reader. Reload, or try a current browser.</p><pre>${h(String(error))}</pre></div>`;
});
