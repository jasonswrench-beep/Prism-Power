import type { Answer, Outcome } from './core';
import type { Row } from './files';
import { parse, withPoint } from './format';
import { blanks, fields, tailed, testOf, text } from './plan';
import type { Field } from './tests';

const MODE = { a_priori: 'Sample size', achieved: 'Power', sensitivity: 'Sensitivity', criterion: 'Criterion', precision: 'Precision' };

/** Where a spreadsheet could begin a cell, before a sign that makes it a formula. Some take tabs, semicolons or lone line ends as new cells. */
const FORMULA = /(^|[;\t\r\n])(?=\s*[=+\-@＝＋－＠])/g;

function cell(v: string | number | undefined): string {
  let t = v === undefined ? '' : String(v);
  // Text from a file must not run as a formula in a spreadsheet. A plain number, such as -.5, stays one.
  if (typeof v === 'string' && parse(t) === null) t = t.replace(FORMULA, "$1'");
  return /[",;\t\r\n]/.test(t) ? `"${t.replace(/"/g, '""')}"` : t;
}

/** The batch as a table: what was entered, then what was found, at full precision. */
export function batchCsv(rows: Row[], answers: Outcome<Answer>[]): string {
  const used = [...new Set(rows.flatMap((r) => fields(r.plan)))] as Field[];
  const found = ['n1', 'n2', 'total', 'effect', 'effect_below', 'alpha', 'power', 'beta', 'width'] as const;
  const lines = rows.map(({ name, plan }, i) => {
    const got = answers[i];
    const a = got && 'ok' in got ? got.ok : undefined;
    const problem = got && 'errors' in got ? (blanks(plan).length > 0 ? 'Some inputs are empty.' : got.errors.map((e) => withPoint(e.message, text(plan, e.field as Field))).join(' ')) : '';
    const has = fields(plan);
    return [name, testOf(plan).name, MODE[plan.mode], tailed(plan) ? plan.tails : undefined, ...used.map((f) => (has.includes(f) ? text(plan, f) : undefined)), ...found.map((k) => a?.[k]), a?.recruit?.total, problem];
  });
  const head = ['name', 'test', 'question', 'tails', ...used.map((f) => `input_${f}`), ...found.map((k) => `answer_${k}`), 'answer_recruit', 'problem'];
  // The mark at the start tells a spreadsheet that the text is UTF-8.
  return `\ufeff${[head, ...lines].map((l) => l.map(cell).join(',')).join('\r\n')}\r\n`;
}
