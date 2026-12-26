import { useEffect, useState } from 'react';
import icon from './assets/PrismPower.svg';
import { ask, type Answer, type FieldError, type Mode } from './core';
import { count, decimal, headline, parse, probability } from './format';
import { Plot } from './Plot';

type Field = 'd' | 'alpha' | 'power' | 'n1' | 'n2' | 'ratio' | 'beta_alpha' | 'width' | 'confidence';

const MODES: { id: Mode; name: string; question: string; fields: Field[]; tails: boolean }[] = [
  { id: 'a_priori', name: 'Sample size', question: 'How many participants do I need?', fields: ['d', 'power', 'alpha', 'ratio'], tails: true },
  { id: 'achieved', name: 'Power', question: 'How much power does my planned study have?', fields: ['d', 'n1', 'n2', 'alpha'], tails: true },
  { id: 'sensitivity', name: 'Sensitivity', question: 'How small an effect can my sample detect?', fields: ['n1', 'n2', 'power', 'alpha'], tails: true },
  { id: 'criterion', name: 'Criterion', question: 'Which alpha balances the two kinds of error?', fields: ['d', 'n1', 'n2', 'beta_alpha'], tails: true },
  { id: 'precision', name: 'Precision', question: 'How many participants for a confidence interval of a chosen width?', fields: ['width', 'confidence', 'ratio'], tails: false },
];

const FIELDS: Record<Field, { label: string; help: string }> = {
  d: { label: 'Effect size (Cohen’s d)', help: 'The difference between the two means, in standard deviations. Use the smallest difference that would matter for your question.' },
  alpha: { label: 'Alpha', help: 'The chance of a false alarm you accept when there is no real difference. Usually .05.' },
  power: { label: 'Power', help: 'The chance of detecting the effect if it is real. Often .80 or .90.' },
  n1: { label: 'Group 1 size', help: 'The number of participants in the first group.' },
  n2: { label: 'Group 2 size', help: 'The number of participants in the second group.' },
  ratio: { label: 'Group 2 size ÷ group 1 size', help: 'Use 1 for equal groups, or 2 if group 2 will be twice as large.' },
  beta_alpha: { label: 'Beta ÷ alpha', help: 'Use 1 if missing a real effect is as serious as a false alarm, or 4 if a false alarm is four times as serious.' },
  width: { label: 'Interval width', help: 'The full width of the confidence interval for the mean difference, in standard deviations. Narrower is more precise.' },
  confidence: { label: 'Confidence level', help: 'Usually .95.' },
};

const START: Record<Field, string> = { d: '', alpha: '.05', power: '.80', n1: '', n2: '', ratio: '1', beta_alpha: '1', width: '', confidence: '.95' };

export function App() {
  const [modeId, setMode] = useState<Mode>('a_priori');
  const [tails, setTails] = useState(2);
  const [text, setText] = useState(START);
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [errors, setErrors] = useState<FieldError[]>([]);
  const mode = MODES.find((m) => m.id === modeId)!;
  const blank = mode.fields.filter((f) => text[f].trim() === '');

  useEffect(() => {
    const active = MODES.find((m) => m.id === modeId)!;
    const request: Record<string, unknown> = { mode: modeId, ...(active.tails ? { tails } : {}) };
    for (const f of active.fields) request[f] = parse(text[f]);
    let current = true;
    void ask(request).then((outcome) => {
      if (!current) return; // a later keystroke has already asked again
      setAnswer('ok' in outcome ? outcome.ok : null);
      setErrors('ok' in outcome ? [] : outcome.errors);
    });
    return () => {
      current = false;
    };
  }, [modeId, tails, text]);

  // A box still empty is a step not taken yet, not a mistake.
  const problem = (f: Field) => (blank.includes(f) ? undefined : errors.find((e) => e.field === f)?.message);
  const other = errors.find((e) => !mode.fields.includes(e.field as Field));
  const shown = answer && answer.mode === modeId ? answer : null;

  return (
    <div className="app">
      <header className="titlebar">
        <img src={icon} alt="" />
        <h1>Prism Power</h1>
        <span className="sep" aria-hidden="true" />
        <span className="test">Independent-samples t test</span>
      </header>
      <main>
        <form className="card inputs" onSubmit={(e) => e.preventDefault()}>
          <fieldset className="modes">
            <legend>What do you want to know?</legend>
            {MODES.map((m) => (
              <label key={m.id} className={m.id === modeId ? 'mode on' : 'mode'}>
                <input type="radio" name="mode" checked={m.id === modeId} onChange={() => setMode(m.id)} />
                <span>
                  <b>{m.name}</b>
                  <small>{m.question}</small>
                </span>
              </label>
            ))}
          </fieldset>
          {mode.fields.map((f) => {
            const bad = problem(f);
            return (
              <div className="field" key={f}>
                <label htmlFor={f}>{FIELDS[f].label}</label>
                <input
                  id={f}
                  type="text"
                  inputMode="decimal"
                  autoComplete="off"
                  value={text[f]}
                  aria-invalid={bad ? true : undefined}
                  aria-describedby={bad ? `${f}-bad ${f}-help` : `${f}-help`}
                  onChange={(e) => setText({ ...text, [f]: e.target.value })}
                />
                {bad && <p className="bad" id={`${f}-bad`}>{bad}</p>}
                <p className="help" id={`${f}-help`}>{FIELDS[f].help}</p>
              </div>
            );
          })}
          {mode.tails && (
            <fieldset className="field tails">
              <legend>Test</legend>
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
            {shown ? <Headline answer={shown} text={text} tails={tails} /> : <Waiting blank={blank} other={other} />}
          </div>
          {shown && (
            <>
              <Plot curve={shown.curve} />
              <Details answer={shown} />
            </>
          )}
        </section>
      </main>
    </div>
  );
}

function Headline({ answer, text, tails }: { answer: Answer; text: Record<Field, string>; tails: number }) {
  const h = headline(answer, { confidence: parse(text.confidence), beta_alpha: parse(text.beta_alpha), tails });
  return (
    <>
      <p className="figure">
        <strong>{h.figure}</strong> {h.label}
      </p>
      <p className="sentence">{h.sentence}</p>
    </>
  );
}

function Waiting({ blank, other }: { blank: Field[]; other?: FieldError }) {
  const names = blank.map((f) => FIELDS[f].label.toLowerCase().replace('cohen’s', 'Cohen’s'));
  const list = names.length > 1 ? `${names.slice(0, -1).join(', ')} and ${names.at(-1)}` : names[0];
  return (
    <div className="waiting">
      <img src={icon} alt="" />
      <p>{list ? `Enter the ${list} to see the answer.` : (other?.message ?? 'Check the marked inputs to see the answer.')}</p>
    </div>
  );
}

function Details({ answer: a }: { answer: Answer }) {
  const rows: [string, string][] = [
    ['Group 1', count(a.n1)],
    ['Group 2', count(a.n2)],
    ['Total', count(a.total)],
  ];
  if (a.d !== undefined) rows.push(['Effect size (d)', decimal(a.d, 3)]);
  if (a.alpha !== undefined) rows.push(['Alpha', probability(a.alpha)]);
  if (a.power !== undefined) rows.push(['Power', probability(a.power)]);
  if (a.beta !== undefined) rows.push(['Beta', probability(a.beta)]);
  if (a.width !== undefined) rows.push(['Interval width (SDs)', decimal(a.width, 3)]);
  rows.push(['Degrees of freedom', count(a.df)], ['Critical t', decimal(a.critical_t, 3)]);
  if (a.noncentrality !== undefined) rows.push(['Noncentrality', decimal(a.noncentrality, 3)]);
  return (
    <>
      <h2>Details</h2>
      <dl className="details">
        {rows.map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      <p className="help">{a.mode === 'precision' ? 'The expected interval from Student’s t, assuming equal variances in the two groups.' : 'Exact noncentral t, assuming equal variances in the two groups.'}</p>
    </>
  );
}
