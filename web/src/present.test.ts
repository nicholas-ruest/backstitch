import { describe, expect, it } from 'vitest';
import sample from './contract.sample.json';
import { clock, escapeHtml, excerpt, kindFromName } from './present';
import type { View } from './types';

const view = sample as unknown as View;

describe('presentation', () => {
  it('matches the Rust contract', () => {
    expect(Object.keys(view).sort()).toEqual(['analysis', 'corrections', 'handoff', 'reading', 'redoable', 'saved', 'sources']);
    expect(Object.keys(view.analysis.decisions[0] ?? {}).sort()).toEqual(
      ['act', 'certain', 'id', 'mentions', 'origin', 'position', 'source', 'speaker', 'status', 'text', 'topic']);
    expect(view.reading.questions[0]?.missing).toBe('budget');
    expect(Array.isArray(view.reading.settle)).toBe(true);
    expect(view.reading.threads[0]?.steps[1]?.link).toBeTruthy();
  });
  it('excerpts only within one source', () => {
    const id = view.analysis.passages[0]?.id ?? { source: 0, line: 1 };
    expect(excerpt(view.analysis.passages, id)).toHaveLength(2);
    expect(excerpt(view.analysis.passages, { source: 9, line: 1 })).toEqual([]);
  });
  it('formats and escapes', () => {
    expect(clock(605)).toBe('10:05');
    expect(escapeHtml('<b "x">')).toBe('&#60;b &#34;x&#34;&#62;');
    expect(kindFromName('call.VTT')).toBe('vtt');
  });
});
