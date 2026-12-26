import { useEffect, useState } from 'react';
import icon from './assets/PrismPower.svg';
import { ask, type Answer, type FieldError, type Mode } from './core';
import { details, headline, parse, type Asked } from './format';
import { Plot } from './Plot';
import { FAMILIES, fieldsFor, TERMS, TESTS, words, type Field, type TestInfo } from './tests';

const MODES: { id: Mode; name: string; question: (test: TestInfo) => string }[] = [
  { id: 'a_priori', name: 'Sample size', question: (t) => `How many ${t.pairs ? 'pairs' : 'participants'} do I need?` },
  { id: 'achieved', name: 'Power', question: () => 'How much power does my planned study have?' },
  { id: 'sensitivity', name: 'Sensitivity', question: () => 'How small an effect can my sample detect?' },
  { id: 'criterion', name: 'Criterion', question: () => 'Which alpha balances the two kinds of error?' },
  { id: 'precision', name: 'Precision', question: (t) => `How many ${t.pairs ? 'pairs' : 'participants'} for a confidence interval of a chosen width?` },
];

/** What a box holds until it is typed in. The effect, and the size of a study, are never guessed. */
const START: Partial<Record<Field, string>> = { alpha: '.05', power: '.80', ratio: '1', beta_alpha: '1', confidence: '.95', levels_c: '1', term: 'ab' };
/** These keep their values from one test to the next. The others mean something different in each. */
const SHARED: Field[] = ['alpha', 'power', 'ratio', 'beta_alpha', 'confidence'];
const key = (test: string, f: Field) => (SHARED.includes(f) ? f : `${test}.${f}`);

export function App() {
  const [testId, setTest] = useState(TESTS[0]!.id);
  const [modeId, setMode] = useState<Mode>('a_priori');
  const [tails, setTails] = useState(2);
  const [typed, setTyped] = useState<Record<string, string>>({});
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [errors, setErrors] = useState<FieldError[]>([]);
  const test = TESTS.find((t) => t.id === testId)!;
  const fields = fieldsFor(test, modeId);
  const text = (f: Field) => typed[key(testId, f)] ?? START[f] ?? '';
  const blank = fields.filter((f) => text(f).trim() === '');
  const tailed = test.tailed && modeId !== 'precision';

  const request: Record<string, unknown> = { test: testId, mode: modeId, ...(tailed ? { tails } : {}) };
  for (const f of fields) request[f] = f === 'term' ? text(f) : parse(text(f));
  const asking = JSON.stringify(request);

  useEffect(() => {
    let current = true;
    void ask(JSON.parse(asking) as Record<string, unknown>).then((outcome) => {
      if (!current) return; // a later keystroke has already asked again
      setAnswer('ok' in outcome ? outcome.ok : null);
      setErrors('ok' in outcome ? [] : outcome.errors);
    });
    return () => {
      current = false;
    };
  }, [asking]);

  // A box still empty is a step not taken yet, not a mistake.
  const problem = (f: Field) => (blank.includes(f) ? undefined : errors.find((e) => e.field === f)?.message);
  const other = errors.find((e) => !fields.includes(e.field as Field));
  const shown = answer && answer.mode === modeId && answer.test === testId ? answer : null;

  return (
    <div className="app">
      <header className="titlebar">
        <img src={icon} alt="" />
        <h1>Prism Power</h1>
      </header>
      <main>
        <form className="card inputs" onSubmit={(e) => e.preventDefault()}>
          <div className="field">
            <label htmlFor="test">Which test will you use?</label>
            <select id="test" value={testId} onChange={(e) => setTest(e.target.value)}>
              {FAMILIES.map((family) => (
                <optgroup key={family} label={family}>
                  {TESTS.filter((t) => t.family === family).map((t) => (
                    <option key={t.id} value={t.id}>{t.name}</option>
                  ))}
                </optgroup>
              ))}
            </select>
          </div>
          <fieldset className="modes">
            <legend>What do you want to know?</legend>
            {MODES.map((m) => (
              <label key={m.id} className={m.id === modeId ? 'mode on' : 'mode'}>
                <input type="radio" name="mode" checked={m.id === modeId} onChange={() => setMode(m.id)} />
                <span>
                  <b>{m.name}</b>
                  <small>{m.question(test)}</small>
                </span>
              </label>
            ))}
          </fieldset>
          {fields.map((f) => {
            const bad = problem(f);
            const { label, help } = words(test, f);
            const box = {
              id: f,
              value: text(f),
              'aria-invalid': bad ? true : undefined,
              'aria-describedby': bad ? `${f}-bad ${f}-help` : `${f}-help`,
              onChange: (e: { target: { value: string } }) => setTyped({ ...typed, [key(testId, f)]: e.target.value }),
            };
            return (
              <div className="field" key={f}>
                <label htmlFor={f}>{label}</label>
                {f === 'term' ? (
                  <select {...box}>
                    {/* Without a third factor its effects aren't offered, except one already chosen. */}
                    {TERMS.filter((t) => !t.id.includes('c') || parse(text('levels_c')) !== 1 || t.id === text(f)).map((t) => (
                      <option key={t.id} value={t.id}>{t.name}</option>
                    ))}
                  </select>
                ) : (
                  <input {...box} type="text" inputMode="decimal" autoComplete="off" />
                )}
                {bad && <p className="bad" id={`${f}-bad`}>{bad}</p>}
                <p className="help" id={`${f}-help`}>{help}</p>
              </div>
            );
          })}
          {tailed && (
            <fieldset className="field tails">
              <legend>Direction</legend>
              <label>
                <input type="radio" name="tails" checked={tails === 2} onChange={() => setTails(2)} /> Two-sided
              </label>
              <label>
                <input type="radio" name="tails" checked={tails === 1} onChange={() => setTails(1)} /> One-sided
              </label>
              <p className="help">Two-sided looks for a difference in either direction. Use one-sided only if a difference the other way would not matter.</p>
            </fieldset>
          )}
        </form>
        <section className="card result" aria-label="Answer">
          <div aria-live="polite" aria-atomic="true">
            {shown ? <Headline test={test} answer={shown} asked={{ tails, value: (f) => parse(text(f)) }} /> : <Waiting names={blank.map((f) => words(test, f).label)} other={other} />}
          </div>
          {shown && (
            <>
              <Plot test={test} curve={shown.curve} />
              <Details test={test} answer={shown} />
            </>
          )}
        </section>
      </main>
    </div>
  );
}

function Headline({ test, answer, asked }: { test: TestInfo; answer: Answer; asked: Asked }) {
  const h = headline(test, answer, asked);
  return (
    <>
      <p className="figure">
        <strong>{h.figure}</strong> {h.label}
      </p>
      <p className="sentence">{h.sentence}</p>
      {h.note && <p className="note">{h.note}</p>}
    </>
  );
}

function Waiting({ names, other }: { names: string[]; other?: FieldError }) {
  // Labels start with a capital; inside a sentence they don't, unless they start with a symbol such as R².
  const inside = names.map((n) => n.replace(/^[A-Z](?=[a-z])/, (c) => c.toLowerCase()));
  const list = inside.length > 1 ? `${inside.slice(0, -1).join(', ')} and ${inside.at(-1)}` : inside[0];
  return (
    <div className="waiting">
      <img src={icon} alt="" />
      <p>{list ? `To see the answer, enter: ${list}.` : (other?.message ?? 'Check the marked inputs to see the answer.')}</p>
    </div>
  );
}

function Details({ test, answer }: { test: TestInfo; answer: Answer }) {
  return (
    <>
      <h2>Details</h2>
      <dl className="details">
        {details(test, answer).map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      <p className="help">{answer.mode === 'precision' ? test.intervalMethod : test.method}</p>
    </>
  );
}
