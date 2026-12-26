import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { blanks, request } from '../plan';
import { TESTS } from '../tests';
import { examplePlan, found, TEST_HELP, titleOf } from './pages';

const folder = new URL('./pages/', import.meta.url);
const pages = readdirSync(folder).map((name) => ({ id: name.replace(/^\d+-|\.md$/g, ''), text: readFileSync(new URL(name, folder), 'utf8') }));

test('every test has its help and an example that fills every box', () => {
  assert.deepEqual(Object.keys(TEST_HELP).sort(), TESTS.map((t) => t.id).sort());
  for (const t of TESTS) {
    const plan = examplePlan(t.id);
    assert.deepEqual(blanks(plan), [], t.id);
    for (const [field, typed] of Object.entries(TEST_HELP[t.id]!.example.typed)) assert.equal(String(request(plan)[field]), String(field === 'term' ? typed : Number(typed)), t.id);
  }
});

test('links lead somewhere, and every test is offered under “Choosing a test”', () => {
  const ids = [...pages.map((p) => p.id), ...TESTS.map((t) => t.id)];
  assert.equal(new Set(ids).size, ids.length);
  for (const { id, text } of pages) {
    assert.ok(titleOf(text));
    for (const [, to] of text.matchAll(/\]\(page:(.+?)\)/g)) assert.ok(ids.includes(to!), `${id} links to ${to}`);
  }
  const choosing = pages.find((p) => p.id === 'tests')!.text;
  for (const t of TESTS) assert.ok(choosing.includes(`(page:${t.id})`), t.id);
});

test('searching ignores accents, quotes and the order of words', () => {
  assert.ok(found('sidak alpha', 'Alpha is shared by *Šidák*’s method'));
  assert.ok(found('fishers', 'Fisher’s exact test'));
  assert.ok(!found('bayes', 'Fisher’s exact test'));
});
