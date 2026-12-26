import test from 'node:test';
import assert from 'node:assert/strict';
import type { Answer } from './core';
import { headline, parse, probability, tickLabel, ticks } from './format';

test('probabilities follow APA style', () => {
  assert.equal(probability(0.8014596), '.801');
  assert.equal(probability(0.00004), '< .001');
  assert.equal(probability(0.99996), '> .999');
  assert.equal(probability(1), '1.000');
});

test('typed numbers', () => {
  assert.equal(parse('.05'), 0.05);
  assert.equal(parse(' 1,250 '), 1250);
  assert.equal(parse('-0.4'), -0.4);
  for (const bad of ['', '.', 'abc', '1e5', '0,5', '1,2', '5%']) assert.equal(parse(bad), null, bad);
});

test('ticks are round and stay inside', () => {
  assert.deepEqual(ticks(0, 1), [0, 0.2, 0.4, 0.6, 0.8, 1]);
  assert.deepEqual(ticks(4, 256), [50, 100, 150, 200, 250]);
  assert.equal(tickLabel('power', 0.2), '.2');
  assert.equal(tickLabel('effect', 0.2), '0.2');
});

test('the confidence level is written without spare zeros', () => {
  const a: Answer = { mode: 'precision', n1: 124, n2: 124, total: 248, df: 246, critical_t: 1.97, width: 0.5003, curve: { x: 'total_n', y: 'width', points: [], answer: [248, 0.5] } };
  const say = (confidence: number) => headline(a, { confidence, beta_alpha: null, tails: 2 }).sentence;
  assert.match(say(0.9), /the 90% confidence/);
  assert.match(say(0.95), /the 95% confidence/);
  assert.match(say(0.999), /the 99\.9% confidence/);
});
