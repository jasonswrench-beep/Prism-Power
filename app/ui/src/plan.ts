// A plan is what has been typed and chosen, kept as text so that it reopens exactly as it was left.

import type { Mode } from './core';
import { parse } from './format';
import { extrasFor, fieldsFor, TESTS, type Field, type TestInfo } from './tests';

export type Source = 'smallest' | 'study' | 'meta' | 'pilot' | 'rough' | 'same';

export interface Plan {
  test: string;
  mode: Mode;
  tails: 1 | 2;
  /** Sample size: whether the plot shows power by size, or size by effect. */
  curve: 'size' | 'effect';
  typed: Record<string, string>;
  source: Source;
  citation: string;
  /** How a published effect was made more cautious, for the methods paragraph. Cleared when the effect is retyped. */
  cautious: string;
}

export const SOURCES: { id: Source; name: string }[] = [
  { id: 'smallest', name: 'It is the smallest effect that would matter' },
  { id: 'study', name: 'A published study' },
  { id: 'meta', name: 'A meta-analysis' },
  { id: 'pilot', name: 'A pilot study' },
  { id: 'rough', name: 'A rule of thumb' },
  { id: 'same', name: 'The results of this same study' },
];
export const CITED: Source[] = ['study', 'meta', 'pilot'];

/** What a box holds until it is typed in. The effect, and the size of a study, are never guessed. */
const START: Partial<Record<Field, string>> = { alpha: '.05', power: '.80', ratio: '1', beta_alpha: '1', confidence: '.95', levels_c: '1', term: 'ab', adjustment: 'none', comparisons: '2', dropout: '0' };
/** These keep their values from one test to the next. The others mean something different in each. */
const SHARED: Field[] = ['alpha', 'power', 'ratio', 'beta_alpha', 'confidence', 'adjustment', 'comparisons', 'dropout'];
const WORDS: Field[] = ['term', 'adjustment'];

export const newPlan = (): Plan => ({ test: TESTS[0]!.id, mode: 'a_priori', tails: 2, curve: 'size', typed: {}, source: 'smallest', citation: '', cautious: '' });
export const testOf = (plan: Plan): TestInfo => TESTS.find((t) => t.id === plan.test)!;

const key = (plan: Plan, f: Field) => (SHARED.includes(f) ? f : `${plan.test}.${f}`);
export const text = (plan: Plan, f: Field) => plan.typed[key(plan, f)] ?? START[f] ?? '';
export const value = (plan: Plan, f: Field) => parse(text(plan, f));

export function type(plan: Plan, f: Field, to: string): Plan {
  return { ...plan, typed: { ...plan.typed, [key(plan, f)]: to }, ...(f === 'effect' ? { cautious: '' } : {}) };
}

export const tailed = (plan: Plan) => testOf(plan).tailed && plan.mode !== 'precision';
export const extras = (plan: Plan) => extrasFor(plan.mode, text(plan, 'adjustment') !== 'none');
export const fields = (plan: Plan) => [...fieldsFor(testOf(plan), plan.mode), ...extras(plan)];
export const blanks = (plan: Plan) => fieldsFor(testOf(plan), plan.mode).filter((f) => text(plan, f).trim() === '');

/** The plan as the core takes it. What can't be read as a number is sent as it was typed, for the core to point out. */
export function request(plan: Plan): Record<string, unknown> {
  const out: Record<string, unknown> = { test: plan.test, mode: plan.mode };
  if (tailed(plan)) out.tails = plan.tails;
  for (const f of fields(plan)) {
    const typed = text(plan, f).trim();
    out[f] = WORDS.includes(f) ? typed : typed === '' ? null : (parse(typed) ?? typed);
  }
  return out;
}
