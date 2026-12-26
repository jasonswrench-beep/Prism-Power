// The help's words. The general pages are Markdown files in `pages`, and `tests.json` has one entry for each test. Its
// worked examples are checked by the core's own tests.

import type { Mode } from '../core';
import { newPlan, type, type Plan } from '../plan';
import type { Field } from '../tests';
import written from './tests.json';

export interface TestHelp {
  use: string;
  assumes: string[];
  effect: string;
  example: { story: string; mode: Mode; typed: Partial<Record<Field, string>>; expect: Record<string, number>; answer: string };
}
export const TEST_HELP = written as unknown as Record<string, TestHelp>;

export const titleOf = (page: string) => /^# (.+)/.exec(page)![1]!;

export function examplePlan(test: string): Plan {
  const { mode, typed } = TEST_HELP[test]!.example;
  return Object.entries(typed).reduce((plan, [field, value]) => type(plan, field as Field, value), { ...newPlan(), test, mode });
}

/** Letters alone, so that a search needs no accents, curly quotes or asterisks. */
const bare = (text: string) => text.toLowerCase().normalize('NFKD').replace(/[\u0300-\u036f*'’]/g, '');
/** Whether every word of a search is in the text. */
export const found = (search: string, text: string) => bare(search).split(/\s+/).every((word) => bare(text).includes(word));
