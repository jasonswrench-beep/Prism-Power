import test from 'node:test';
import assert from 'node:assert/strict';
import type { Answer } from './core';
import { alphaValue, details, effectValue, headline, parse, probability, tickLabel, ticks, withPoint } from './format';
import { fieldsFor, TESTS, words, type Field } from './tests';

const find = (id: string) => TESTS.find((t) => t.id === id)!;
const d = find('t_independent');

test('probabilities follow APA style', () => {
  assert.equal(probability(0.8014596), '.801');
  assert.equal(probability(0.00004), '< .001');
  assert.equal(probability(0.99996), '> .999');
  assert.equal(probability(1), '1.000');
});

test('an alpha keeps the figures it needs', () => {
  assert.deepEqual([0.05, 0.0125, 0.05 / 3, 0.001, 0.1, 0.00005].map(alphaValue), ['.05', '.0125', '.0167', '.001', '.10', '.00005']);
});

test('typed numbers', () => {
  assert.equal(parse('.05'), 0.05);
  assert.equal(parse(' 1,250 '), 1250);
  assert.equal(parse('-0.4'), -0.4);
  for (const bad of ['', '.', 'abc', '1e5', '0,5', '0,500', ',050', '1,2', '12,3456', '5%']) assert.equal(parse(bad), null, bad);
  assert.equal(parse('12,345,678.5'), 12345678.5);
  assert.equal(withPoint('Too big.', '0,5'), 'Too big. Use a point for decimals, such as 0.5.');
  for (const other of ['abc', '1,250', '1,2,3', '.5']) assert.equal(withPoint('No.', other), 'No.', other);
});

test('an actual alpha is not rounded past the limit', () => {
  assert.deepEqual(details(find('one_proportion'), answer('one_proportion', { alpha: 0.0625, stats: [['actual_alpha', 0.0625]] })).filter(([k]) => /alpha/i.test(k)).map(([, v]) => v), ['.0625', '.0625']);
});

test('ticks are round and stay inside', () => {
  assert.deepEqual(ticks(0, 1), [0, 0.2, 0.4, 0.6, 0.8, 1]);
  assert.deepEqual(ticks(4, 256), [50, 100, 150, 200, 250]);
  assert.equal(tickLabel(d, 'power', 0.2), '.2');
  assert.equal(tickLabel(d, 'effect', 0.2), '0.2');
  assert.equal(tickLabel(find('two_correlations'), 'effect', -0.2), '−.2');
});

test('effects keep the decimals they need', () => {
  assert.equal(effectValue(d, 0.5), '0.50');
  assert.equal(effectValue(d, 0.125), '0.125');
  assert.equal(effectValue(d, 0.002), '0.002');
  assert.equal(effectValue(d, 0.6382), '0.6382');
  assert.equal(effectValue(d, 0.6382, 3), '0.638');
  assert.equal(effectValue(find('pearson'), -0.3), '−.30');
});

const answer = (test: string, rest: Partial<Answer>): Answer => ({
  test, mode: 'a_priori', n1: 64, cells: 1, total: 64, effect: 0.5, alpha: 0.05, power: 0.8014, beta: 0.1986, stats: [],
  curve: { x: 'total_n', y: 'power', points: [[4, 0.1], [128, 0.99]], answer: [64, 0.8014] }, ...rest,
});
const say = (id: string, rest: Partial<Answer>, values: Partial<Record<Field, number>> = {}, tails = 2) =>
  headline(find(id), answer(id, rest), { tails, value: (f) => values[f] ?? null });

test('answers read as sentences', () => {
  assert.equal(say('t_independent', { n2: 64, total: 128 }).sentence, 'With 64 in group 1 and 64 in group 2, a two-sided test has power of .801 to detect a true difference of d = 0.50.');
  assert.equal(say('anova_oneway', { n1: 53, cells: 3, total: 159, effect: 0.25 }).sentence, 'With 53 in each of 3 groups, the test has power of .801 to detect a true effect of f = 0.25.');
  assert.equal(say('t_paired', { mode: 'achieved' }, {}, 1).sentence, 'Given a true difference of d = 0.50, a one-sided test with 64 pairs would give a significant result about 80% of the time.');
  assert.match(say('one_proportion', { effect: 0.65, steady_total: 93 }, { baseline: 0.5 }).notes[0]!, /total of 93/);
  assert.match(say('two_proportions', { effect: 0.45, n2: 64 }, { baseline: 0.3 }).sentence, /true proportions of \.30 in group 1 and \.45 in group 2/);
});

test('a detectable proportion says which way it lies', () => {
  const curve = (to: number): Answer['curve'] => ({ x: 'effect', y: 'power', points: [[0.5, 0.05], [to, 1]], answer: [to, 0.8] });
  assert.match(say('one_proportion', { mode: 'sensitivity', effect: 0.68, effect_below: 0.32, curve: curve(0.9) }).sentence, /is \.680 or higher, or \.320 or lower/);
  assert.match(say('one_proportion', { mode: 'sensitivity', effect: 0.2, curve: curve(0.1) }).sentence, /is \.200 or lower\./);
});

test('the confidence level is written without spare zeros', () => {
  const level = (confidence: number) => say('t_independent', { mode: 'precision', width: 0.5003, n2: 64 }, { confidence }).sentence;
  assert.match(level(0.9), /the 90% confidence/);
  assert.match(level(0.95), /the 95% confidence/);
  assert.match(level(0.999), /the 99\.9% confidence/);
});

test('every box has a label and help, and every detail a name', () => {
  for (const t of TESTS) {
    for (const mode of ['a_priori', 'achieved', 'sensitivity', 'criterion', 'precision'] as const) {
      const fields = fieldsFor(t, mode);
      assert.equal(new Set(fields).size, fields.length);
      for (const f of fields) assert.ok(words(t, f).label && words(t, f).help, `${t.id} ${f}`);
    }
  }
  assert.deepEqual(details(find('mcnemar'), answer('mcnemar', { stats: [['expected_discordant', 12.84]] })).at(-1), ['Pairs expected to change', '12.8']);
});
