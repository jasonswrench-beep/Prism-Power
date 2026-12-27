import test from 'node:test';
import assert from 'node:assert/strict';
import type { Answer } from './core';
import { batchCsv } from './csv';
import { pdf, pdfText } from './figure';
import { read, write } from './files';
import { newPlan, request, type, type Plan } from './plan';
import { TESTS } from './tests';
import { MEASURES, TOOLS, toolsFor } from './tools';
import { html, paragraph, plain, references } from './paragraph';

const day = new Date(2027, 0, 5);
const plan = (change: Partial<Plan> = {}, typed: Record<string, string> = {}): Plan => ({ ...newPlan(), ...change, typed: { 't_independent.effect': '.5', ...typed } });
const answer = (rest: Partial<Answer> = {}): Answer => ({ test: 't_independent', mode: 'a_priori', n1: 64, n2: 64, cells: 1, total: 128, effect: 0.5, alpha: 0.05, power: 0.8014596, beta: 0.1985404, stats: [], ...rest });

test('the methods paragraph says everything a reader needs', () => {
  assert.equal(
    paragraph(plan(), answer(), '1.0.0', day),
    'We used Prism Power (Version 1.0.0; Wrench, 2026) to plan the sample size for an independent-samples *t* test. With a two-sided alpha of .05, 128 participants (64 in group 1 and 64 in group 2) are needed for power of at least .80 to detect a true difference of *d* = 0.50. This is the smallest effect that would matter for our research question. The analysis was run on January 5, 2027.',
  );
  const careful = plan({ source: 'study', citation: 'Rivera & Cho, 2021', cautious: 'reduced by 20% to be cautious' }, { adjustment: 'bonferroni', comparisons: '4', dropout: '.1' });
  const text = paragraph(careful, answer({ alpha: 0.0125, alpha_overall: 0.05, recruit: { n1: 72, n2: 72, total: 144 } }), '1.0.0', day);
  assert.match(text, /two-sided alpha of \.05 \(\.0125 for each of 4 tests, with a Bonferroni correction\)/);
  assert.match(text, /comes from a published study \(Rivera & Cho, 2021\), reduced by 20% to be cautious\./);
  assert.match(text, /Allowing for 10% dropout, we plan to recruit 144 participants \(72 and 72\)\./);
});

test('every test has a paragraph for every question', () => {
  for (const t of TESTS) {
    for (const mode of ['a_priori', 'achieved', 'sensitivity', 'criterion', 'precision'] as const) {
      const own = Object.fromEntries(t.own.filter((f) => f !== 'term').map((f) => [`${t.id}.${f}`, '2']));
      const text = paragraph({ ...newPlan(), test: t.id, mode, typed: own }, answer({ test: t.id, mode, effect: 0.3 }), '1.0.0', day);
      assert.doesNotMatch(text, /undefined|NaN|null|\.\.|  /, `${t.id} ${mode}: ${text}`);
      assert.equal(text.split('*').length % 2, 1, `italics are closed: ${text}`);
    }
  }
});

test('the paragraph names the design where the test alone is not enough', () => {
  const say = (id: string, own: Record<string, string>) => plain(paragraph({ ...newPlan(), test: id, typed: Object.fromEntries(Object.entries(own).map(([k, v]) => [`${id}.${k}`, v])) }, answer({ test: id }), '1.0.0', day));
  assert.match(say('anova_factorial', { levels_a: '2', levels_b: '3' }), /a factorial ANOVA \(the A × B interaction in a 2 × 3 design\)\./);
  assert.match(say('anova_factorial', { levels_a: '2', levels_b: '3', levels_c: '4', term: 'a' }), /\(the main effect of A in a 2 × 3 × 4 design\)/);
  assert.match(say('regression_increase', { predictors: '5', tested: '2', baseline: '.2' }), /\(2 of 5 predictors tested; the others explain an R² of \.20\)/);
  const narrow = plan({ mode: 'precision' }, { 't_independent.width': '.125' });
  assert.match(paragraph(narrow, answer({ mode: 'precision' }), '1.0.0', day), /no more than 0\.125 standard deviations wide/);
});

test('references follow what was used, and copy safely', () => {
  assert.equal(references(plan(), answer(), '1.0.0').length, 1);
  assert.match(references(plan({ source: 'rough' }), answer(), '1.0.0')[0]!, /^Cohen/);
  assert.equal(html('*a* & <b>'), '<em>a</em> &amp; &lt;b&gt;');
  assert.equal(plain('*Prism Power* 1'), 'Prism Power 1');
});

test('a saved file reopens exactly, and a damaged one is refused', () => {
  const work = { plan: plan({ tails: 1, source: 'meta', citation: 'Übel, 2020' }), batch: [{ name: 'A', plan: plan({ mode: 'precision' }) }] };
  const text = write(work, '1.0.0');
  assert.deepEqual(read(text), work);
  assert.throws(() => read(text.slice(0, -9)), /damaged/);
  assert.throws(() => read('{}'), /isn’t a Prism Power file/);
  assert.throws(() => read('null'), /isn’t a Prism Power file/);
  assert.throws(() => read(text.replace('"format": 1', '"format": 2')), /newer version/);
  assert.throws(() => read(text.replace('"meta"', '"rumor"')), /damaged/);
  assert.throws(() => read(text.replace('"t_independent"', '"constructor"')), /damaged/);
  assert.throws(() => read(text.replace('"batch": [', '"batch": [null,')), /damaged/);
});

test('a batch exports what was typed and what was found', () => {
  const rows = [{ name: '=1+1, "x"', plan: plan() }, { name: 'B', plan: type(plan({ mode: 'sensitivity' }), 'n1', '') }];
  const lines = batchCsv(rows, [{ ok: answer() }, { errors: [{ field: 'n1', message: 'Enter a number.' }] }]).slice(1).trim().split('\r\n');
  assert.equal(lines.length, 3);
  assert.ok(lines[1]!.startsWith(`"'=1+1, ""x""",`));
  assert.match(lines[1]!, /0\.8014596/);
  assert.match(lines[2]!, /Some inputs are empty\.$/);
  assert.equal(new Set([lines[0], lines[2]].map((l) => l!.split(',').length)).size, 1);
});

test('nothing in a batch runs as a formula in a spreadsheet', () => {
  const first = (name: string, typed: Record<string, string> = {}) => batchCsv([{ name, plan: plan({}, typed) }], []).slice(1).split('\r\n')[1]!;
  for (const [name, safe] of [
    ['-1+LEN("x")', `"'-1+LEN(""x"")",`],
    ['+5+A1', "'+5+A1,"],
    [' =1+1', "' =1+1,"],
    ['＝1+1', "'＝1+1,"],
    ['x\r=1+1', `"x\r'=1+1",`],
    ['x\n=1+1', `"x\n'=1+1",`],
    ['x;=1+1', `"x;'=1+1",`],
    ['x\t=1+1', `"x\t'=1+1",`],
    ['-.5', '-.5,'],
    ['Pre-test = 5; a+b', '"Pre-test = 5; a+b",'],
  ] as const) assert.ok(first(name).startsWith(safe), name);
  assert.match(first('A', { alpha: '-1+A1' }), /,'-1\+A1,/);
});

test('typing an effect forgets how the last one was made cautious', () => {
  assert.equal(type(plan({ cautious: 'x' }), 'effect', '.4').cautious, '');
  assert.equal(type(plan({ cautious: 'x' }), 'power', '.9').cautious, 'x');
  assert.equal(request(plan({}, { alpha: 'five' })).alpha, 'five');
});

test('every test has effect size tools', () => {
  for (const t of TESTS) assert.ok(toolsFor(t.id).length > 0, t.id);
  for (const t of TOOLS) assert.equal(new Set(t.inputs.map((i) => i.id)).size, t.inputs.length, t.id);
  assert.ok(Object.values(MEASURES).every(Boolean));
});

test('a PDF points to each of its parts', () => {
  const bytes = pdf('BT ET', 200, 100);
  const text = String.fromCharCode(...bytes);
  const at = [...text.matchAll(/^(\d{10}) 00000 n $/gm)].map((m) => Number(m[1]));
  assert.equal(at.length, 6);
  at.forEach((n, i) => assert.ok(text.startsWith(`${i + 1} 0 obj`, n)));
  assert.ok(text.startsWith('xref', Number(/startxref\n(\d+)/.exec(text)![1])));
  assert.equal(pdfText('(−1) R²'), '\\(\u00961\\) R²');
});
