import { useEffect, useState, type ReactNode } from 'react';
import icon from './assets/PrismPower.svg';
import { ask, type Answer, type FieldError, type Mode } from './core';
import { details, headline, withPoint } from './format';
import { Boxes } from './Boxes';
import { Code } from './Code';
import { blanks, CITED, extras, fields, request, SOURCES, tailed, testOf, text, type, value, type Plan, type Source } from './plan';
import { Plot } from './Plot';
import { Scenarios } from './Scenarios';
import { FAMILIES, fieldsFor, TESTS, words, type Field, type TestInfo } from './tests';
import { ToolBox } from './ToolBox';
import { WriteUp } from './WriteUp';

export const MODES: { id: Mode; name: string; question: (test: TestInfo) => string }[] = [
  { id: 'a_priori', name: 'Sample size', question: (t) => `How many ${t.pairs ? 'pairs' : 'participants'} do I need?` },
  { id: 'achieved', name: 'Power', question: () => 'How much power does my planned study have?' },
  { id: 'sensitivity', name: 'Sensitivity', question: () => 'How small an effect can my sample detect?' },
  { id: 'criterion', name: 'Criterion', question: () => 'Which alpha balances the two kinds of error?' },
  { id: 'precision', name: 'Precision', question: (t) => `How many ${t.pairs ? 'pairs' : 'participants'} for a confidence interval of a chosen width?` },
];

const TABS = ['Plot', 'Table', 'Methods paragraph', 'R code'] as const;
type Tab = (typeof TABS)[number];

export interface Tell {
  (message: string): void;
}

export function PlanView({ plan, change, add, tell, explain, version }: { plan: Plan; change: (p: Plan) => void; add: () => void; tell: Tell; explain: (page: string) => void; version: string }) {
  const [answer, setAnswer] = useState<{ asking: string; ok: Answer } | null>(null);
  const [refused, setRefused] = useState<{ asking: string; errors: FieldError[] }>({ asking: '{}', errors: [] });
  const [tab, setTab] = useState<Tab>('Plot');
  const [warned, setWarned] = useState(false);
  const test = testOf(plan);
  const asking = JSON.stringify({ ...request(plan), curve: plan.curve });

  useEffect(() => {
    let current = true;
    void ask('analyze', JSON.parse(asking)).then((outcome) => {
      if (!current) return; // a later keystroke has already asked again
      setAnswer('ok' in outcome ? { asking, ok: outcome.ok } : null);
      setRefused({ asking, errors: 'ok' in outcome ? [] : outcome.errors });
    });
    return () => {
      current = false;
    };
  }, [asking]);

  // While the next answer is on its way, a problem still stands only if its box hasn't changed since.
  const [now, then] = [asking, refused.asking].map((a) => JSON.parse(a) as Record<string, unknown>);
  const errors = refused.errors.filter((e) => refused.asking === asking || now![e.field] === then![e.field]);

  // A box still empty is a step not taken yet, not a mistake.
  const blank = blanks(plan);
  const problem = (f: Field) => {
    const message = blank.includes(f) ? undefined : errors.find((e) => e.field === f)?.message;
    return message && withPoint(message, text(plan, f));
  };
  const other = errors.find((e) => !fields(plan).some((f) => f === e.field));
  const shown = answer && answer.ok.mode === plan.mode && answer.ok.test === plan.test ? answer.ok : null;
  // Tables, paragraphs and code belong to one exact plan, so they wait until the answer has caught up with it.
  const settled = answer?.asking === asking;
  const main = fieldsFor(test, plan.mode);
  const split = main.indexOf('effect') + 1;
  const observed = plan.mode === 'achieved' && plan.source === 'same';
  const altered = extras(plan).some((f) => plan.typed[f] !== undefined && !['none', '0', ''].includes(plan.typed[f]!));

  return (
    <main>
      <form className="card inputs" onSubmit={(e) => e.preventDefault()}>
        <div className="field">
          <label htmlFor="test">Which test will you use?</label>
          <select id="test" value={plan.test} onChange={(e) => change({ ...plan, test: e.target.value, cautious: '', source: 'smallest', citation: '' })}>
            {FAMILIES.map((family) => (
              <optgroup key={family} label={family}>
                {TESTS.filter((t) => t.family === family).map((t) => (
                  <option key={t.id} value={t.id}>{t.name}</option>
                ))}
              </optgroup>
            ))}
          </select>
          <p className="more">
            <button type="button" className="link" onClick={() => explain(plan.test)}>About this test</button>
            <button type="button" className="link" onClick={() => explain('tests')}>Help me choose</button>
          </p>
        </div>
        <fieldset className="modes">
          <legend>What do you want to know?</legend>
          {MODES.map((m) => (
            <label key={m.id} className={m.id === plan.mode ? 'mode on' : 'mode'}>
              <input type="radio" name="mode" checked={m.id === plan.mode} onChange={() => change({ ...plan, mode: m.id })} />
              <span>
                <b>{m.name}</b>
                <small>{m.question(test)}</small>
              </span>
            </label>
          ))}
        </fieldset>
        <Boxes plan={plan} change={change} fields={main.slice(0, split)} problem={problem} />
        {split > 0 && <EffectSource plan={plan} change={change} />}
        <Boxes plan={plan} change={change} fields={main.slice(split)} problem={problem} />
        {tailed(plan) && (
          <fieldset className="field tails">
            <legend>Direction</legend>
            {([2, 1] as const).map((t) => (
              <label key={t}>
                <input type="radio" name="tails" checked={plan.tails === t} onChange={() => change({ ...plan, tails: t })} /> {t === 2 ? 'Two-sided' : 'One-sided'}
              </label>
            ))}
            <p className="help">Two-sided looks for a difference in either direction. Use one-sided only if a difference the other way would not matter.</p>
          </fieldset>
        )}
        {extras(plan).length > 0 && (
          <Fold open={altered} title={plan.mode === 'a_priori' ? 'Several tests, and dropout' : plan.mode === 'precision' ? 'Dropout' : 'Several tests'}>
            <Boxes plan={plan} change={change} fields={extras(plan)} problem={problem} />
          </Fold>
        )}
      </form>
      <section className="card result" aria-label="Answer">
        {observed && !warned ? (
          <Observed show={() => setWarned(true)} instead={() => change({ ...plan, mode: 'sensitivity' })} />
        ) : (
          <>
            <div aria-live="polite" aria-atomic="true">
              {shown ? <Headline plan={plan} answer={shown} /> : <Waiting names={blank.map((f) => words(test, f).label)} other={other} />}
            </div>
            {shown && (
              <>
                <Tabs tab={tab} choose={setTab} end={<button type="button" onClick={add}>Add to batch</button>} />
                <div role="tabpanel" id="panel" aria-labelledby={`tab-${TABS.indexOf(tab)}`}>
                  {tab === 'Plot' && shown.curve && (
                    <>
                      <Plot test={test} curve={shown.curve} tell={tell}>
                        {plan.mode === 'a_priori' && (
                          <label className="inline">
                            Show{' '}
                            <select value={plan.curve} onChange={(e) => change({ ...plan, curve: e.target.value as Plan['curve'] })}>
                              <option value="size">power by sample size</option>
                              <option value="effect">sample size by effect</option>
                            </select>
                          </label>
                        )}
                      </Plot>
                      <Details test={test} answer={shown} />
                    </>
                  )}
                  {tab !== 'Plot' && !settled && <p className="help">Working…</p>}
                  {tab === 'Table' && settled && <Scenarios plan={plan} />}
                  {tab === 'Methods paragraph' && settled && <WriteUp plan={plan} answer={shown} version={version} tell={tell} />}
                  {tab === 'R code' && settled && <Code plan={plan} tell={tell} />}
                </div>
              </>
            )}
          </>
        )}
      </section>
    </main>
  );
}

/** A folded part of the form that opens by itself when something inside it is in use. */
function Fold({ open, title, children }: { open: boolean; title: string; children: ReactNode }) {
  const [wanted, setWanted] = useState(open);
  return (
    <details className="fold" open={wanted || open} onToggle={(e) => setWanted(e.currentTarget.open)}>
      <summary>{title}</summary>
      {children}
    </details>
  );
}

function EffectSource({ plan, change }: { plan: Plan; change: (p: Plan) => void }) {
  const test = testOf(plan);
  const offered = SOURCES.filter((s) => s.id !== 'rough' || test.rough);
  return (
    <>
      <ToolBox key={plan.test} plan={plan} change={change} />
      <div className="field">
        <label htmlFor="source">Where does it come from?</label>
        <select id="source" value={plan.source} onChange={(e) => change({ ...plan, source: e.target.value as Source })}>
          {offered.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
        </select>
        {CITED.includes(plan.source) && (
          <>
            <input type="text" aria-label="Citation" placeholder="Citation, such as Rivera &amp; Cho, 2021" value={plan.citation} onChange={(e) => change({ ...plan, citation: e.target.value })} />
            <p className="help">Published and pilot effects are often too large. The tools above can make one more cautious.</p>
          </>
        )}
        {plan.source === 'smallest' && <p className="help">The best starting point: a study planned this way can detect anything worth finding.</p>}
        {plan.source === 'rough' && test.rough && (
          <div className="rough">
            {['Small', 'Medium', 'Large'].map((name, i) => (
              <button type="button" key={name} onClick={() => change(type(plan, 'effect', test.rough![i]!))}>{name} ({test.rough![i]})</button>
            ))}
            <p className="help">A last resort. Cohen (1988) offered these as rough guides, and typical effects differ widely between fields.</p>
          </div>
        )}
        {plan.source === 'same' && plan.mode !== 'achieved' && <p className="help">An effect found in one small study is often too large. The tools above can make it more cautious.</p>}
      </div>
    </>
  );
}

function Observed({ show, instead }: { show: () => void; instead: () => void }) {
  return (
    <div className="observed">
      <h2>Power from your own results tells you nothing new</h2>
      <p>Power worked out from the effect a study found is just its <i>p</i> value in another form. If the result was not significant, this “observed power” is always low, so it can’t explain why.</p>
      <p>To learn what your study could have found, ask how small an effect its sample could detect.</p>
      <button type="button" className="main" onClick={instead}>Show the smallest detectable effect</button>
      <button type="button" onClick={show}>Show observed power anyway</button>
    </div>
  );
}

function Headline({ plan, answer }: { plan: Plan; answer: Answer }) {
  const h = headline(testOf(plan), answer, { tails: plan.tails, value: (f) => value(plan, f) });
  return (
    <>
      <p className="figure">
        <strong>{h.figure}</strong> {h.label}
      </p>
      <p className="sentence">{h.sentence}</p>
      {h.notes.map((n) => <p className="note" key={n}>{n}</p>)}
    </>
  );
}

function Tabs({ tab, choose, end }: { tab: Tab; choose: (t: Tab) => void; end: ReactNode }) {
  const move = (by: number) => {
    const next = (TABS.indexOf(tab) + by + TABS.length) % TABS.length;
    choose(TABS[next]!);
    document.getElementById(`tab-${next}`)?.focus();
  };
  return (
    <div className="tabs">
      <div role="tablist" aria-label="About this answer" onKeyDown={(e) => (e.key === 'ArrowRight' ? move(1) : e.key === 'ArrowLeft' ? move(-1) : undefined)}>
        {TABS.map((t, i) => (
          <button type="button" role="tab" key={t} id={`tab-${i}`} aria-controls="panel" aria-selected={t === tab} tabIndex={t === tab ? 0 : -1} onClick={() => choose(t)}>{t}</button>
        ))}
      </div>
      {end}
    </div>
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
