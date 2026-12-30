// Presentation helpers only. No ordering, status or parsing rules live in the browser.
import type { Id, Passage } from './types';

export const USER_SOURCE = 65535;
export const key = (id: Id): string => `${id.source}-${id.line}`;

export function kindFromName(name: string): 'vtt' | 'html' | 'chat' | 'notes' {
  if (/\.vtt$/i.test(name)) return 'vtt';
  if (/\.html?$/i.test(name)) return 'html';
  if (/\.(log|chat)$/i.test(name)) return 'chat';
  return 'notes';
}

export function clock(at: number | null): string {
  if (at === null) return '';
  const day = ((at % 1440) + 1440) % 1440;
  return `${String(Math.floor(day / 60)).padStart(2, '0')}:${String(day % 60).padStart(2, '0')}`;
}

/** The cited passage with one neighbour on each side from the same source. */
export function excerpt(passages: Passage[], id: Id): Passage[] {
  const same = passages.filter((p) => p.id.source === id.source);
  const at = same.findIndex((p) => p.id.line === id.line);
  return at < 0 ? [] : same.slice(Math.max(0, at - 1), at + 2);
}

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}
