// Saving and opening. The app's own window asks where, so this page never names a place on the computer; in a browser
// during development, files are downloaded and chosen instead.

import { inApp } from './core';
import { newPlan, SOURCES, type Plan } from './plan';
import { TESTS } from './tests';

export interface Row {
  name: string;
  plan: Plan;
}
export interface Work {
  plan: Plan;
  batch: Row[];
}

const APP = 'Prism Power';
const FORMAT = 1;

export const write = (work: Work, version: string) => `${JSON.stringify({ app: APP, format: FORMAT, version, ...work }, null, 1)}\n`;

/** Reads a saved file, or says why it can't be read. Nothing from a damaged file is half used. */
export function read(text: string): Work {
  let file: Record<string, unknown>;
  try {
    file = JSON.parse(text) as Record<string, unknown>;
  } catch {
    throw new Error('This file is damaged, or isn’t a Prism Power file.');
  }
  if (typeof file !== 'object' || file === null || file.app !== APP) throw new Error('This isn’t a Prism Power file.');
  if (typeof file.format !== 'number' || file.format > FORMAT) throw new Error('This file was saved by a newer version of Prism Power. Update the app to open it.');
  const plan = (p: unknown): Plan => {
    const start = newPlan();
    const v = p as Plan;
    const known =
      typeof v === 'object' && v !== null && TESTS.some((t) => t.id === v.test) &&
      ['a_priori', 'achieved', 'sensitivity', 'criterion', 'precision'].includes(v.mode) && [1, 2].includes(v.tails) &&
      ['size', 'effect'].includes(v.curve) && SOURCES.some((s) => s.id === v.source) &&
      typeof v.citation === 'string' && typeof v.cautious === 'string' &&
      typeof v.typed === 'object' && v.typed !== null && Object.values(v.typed).every((t) => typeof t === 'string');
    if (!known) throw new Error('This file is damaged: one of its plans can’t be read.');
    return Object.fromEntries(Object.keys(start).map((k) => [k, v[k as keyof Plan]])) as unknown as Plan;
  };
  const batch = Array.isArray(file.batch) ? file.batch : [];
  return { plan: plan(file.plan), batch: batch.map((r: Row) => ({ name: String(r?.name ?? ''), plan: plan(r?.plan) })) };
}

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const tauri = await import('@tauri-apps/api/core');
  return tauri.invoke<T>(cmd, args);
}

function download(name: string, bytes: Uint8Array) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([bytes as BlobPart]));
  a.download = name;
  a.click();
  window.setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

/** Saves an export. False when the person changed their mind. */
export async function saveExport(name: string, bytes: Uint8Array): Promise<boolean> {
  if (inApp()) return invoke<boolean>('save_export', { name, bytes: Array.from(bytes) });
  download(name, bytes);
  return true;
}

/** Saves the work, in the file it came from unless `elsewhere`. Gives the file's name, or null when canceled. */
export async function saveWork(text: string, elsewhere: boolean): Promise<string | null> {
  if (inApp()) return invoke<string | null>('save_work', { text, elsewhere });
  download('Plan.prismpower', new TextEncoder().encode(text));
  return 'Plan.prismpower';
}

export interface Opened {
  name: string;
  text: string;
}
/** Asks for a file to open. Null when canceled. */
export async function openWork(): Promise<Opened | null> {
  if (inApp()) return invoke<Opened | null>('open_work');
  return new Promise((done) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.prismpower';
    input.onchange = () => void input.files?.[0]?.text().then((text) => done({ name: input.files![0]!.name, text }));
    input.oncancel = () => done(null);
    input.click();
  });
}
/** The file the app was started with, when one was double-clicked. */
export const openedWith = async (): Promise<Opened | null> => (inApp() ? invoke<Opened | null>('opened_with') : null);
/** Forgets the current file, so that the next save asks where. */
export const forget = async () => (inApp() ? invoke<null>('forget_work') : null);
