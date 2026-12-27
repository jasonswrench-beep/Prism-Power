import { useEffect, useState } from 'react';
import { choices } from './Boxes';
import { ask, type Answer, type Outcome } from './core';
import { batchCsv } from './csv';
import { saveExport, type Row } from './files';
import { headline, withPoint } from './format';
import { blanks, fields, newPlan, request, tailed, testOf, text, type, value, type Plan } from './plan';
import { MODES, type Tell } from './PlanView';
import { TESTS, words, type Field } from './tests';

/** Many plans side by side. Every row can be changed where it stands. */
export function Batch({ rows, change, open, tell }: { rows: Row[]; change: (rows: Row[]) => void; open: (p: Plan) => void; tell: Tell }) {
  const [answers, setAnswers] = useState<Outcome<Answer>[]>([]);
  const asking = JSON.stringify(rows.map((r) => request(r.plan)));
  useEffect(() => {
    let current = true;
    void ask('batch', JSON.parse(asking)).then((o) => {
      if (current) setAnswers('ok' in o ? o.ok : rows.map(() => o));
    });
    return () => {
      current = false;
    };
  }, [asking]); // eslint-disable-line -- the rows are in `asking`
  const set = (i: number, row: Row) => change(rows.map((r, j) => (j === i ? row : r)));
  const save = () => void saveExport('Prism Power batch.csv', new TextEncoder().encode(batchCsv(rows, answers))).then((done) => done && tell('Saved.'), (e: unknown) => tell(String(e)));

  return (
    <main className="batch">
      <section className="card" aria-label="Batch table">
        <div className="row top">
          <h2>Batch table</h2>
          <button type="button" className="main" onClick={() => change([...rows, { name: `Plan ${rows.length + 1}`, plan: rows.at(-1)?.plan ?? newPlan() }])}>Add a row</button>
          <button type="button" onClick={save} disabled={rows.length === 0}>Export as CSV</button>
        </div>
        {rows.length === 0 && <p className="help">Compare many plans at once. Add a row here, or choose “Add to batch” beside an answer.</p>}
        {rows.length > 0 && (
          <table>
            <thead>
              <tr>
                <th scope="col">Name</th>
                <th scope="col">Test and question</th>
                <th scope="col">Inputs</th>
                <th scope="col">Answer</th>
                <th scope="col"><span className="unseen">Actions</span></th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row, i) => {
                const { plan } = row;
                const test = testOf(plan);
                const got = answers[i];
                const missing = blanks(plan);
                const errors = got && 'errors' in got ? got.errors : [];
                const right = got && 'ok' in got && got.ok.test === plan.test && got.ok.mode === plan.mode ? got.ok : null;
                const say = right && headline(test, right, { tails: plan.tails, value: (f) => value(plan, f) });
                return (
                  <tr key={i}>
                    <td><input type="text" aria-label={`Name of row ${i + 1}`} value={row.name} onChange={(e) => set(i, { ...row, name: e.target.value })} /></td>
                    <td>
                      <select aria-label={`Test of row ${i + 1}`} value={plan.test} onChange={(e) => set(i, { ...row, plan: { ...plan, test: e.target.value, source: 'smallest', citation: '', cautious: '' } })}>
                        {TESTS.map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}
                      </select>
                      <select aria-label={`Question of row ${i + 1}`} value={plan.mode} onChange={(e) => set(i, { ...row, plan: { ...plan, mode: e.target.value as Plan['mode'] } })}>
                        {MODES.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
                      </select>
                    </td>
                    <td>
                      <div className="cells">
                        {fields(plan).map((f) => {
                          const { label } = words(test, f);
                          const options = choices(plan, f);
                          const bad = !missing.includes(f) && errors.some((e) => e.field === f);
                          const box = { value: text(plan, f), 'aria-invalid': bad ? true : undefined, onChange: (e: { target: { value: string } }) => set(i, { ...row, plan: type(plan, f, e.target.value) }) };
                          return (
                            <label key={f}>
                              <span>{label}</span>
                              {options ? <select {...box}>{options.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}</select> : <input type="text" inputMode="decimal" {...box} />}
                            </label>
                          );
                        })}
                        {tailed(plan) && (
                          <label>
                            <span>Direction</span>
                            <select value={plan.tails} onChange={(e) => set(i, { ...row, plan: { ...plan, tails: e.target.value === '1' ? 1 : 2 } })}>
                              <option value="2">Two-sided</option>
                              <option value="1">One-sided</option>
                            </select>
                          </label>
                        )}
                      </div>
                    </td>
                    <td className="said">
                      {say ? <><b>{say.figure}</b> {say.label}{right.recruit && <small>Recruit {right.recruit.total.toLocaleString('en-US')}</small>}</> : missing.length > 0 ? <span className="help">Fill in the empty boxes.</span> : errors.map((e) => <span className="bad" key={e.field}>{withPoint(e.message, text(plan, e.field as Field))}</span>)}
                    </td>
                    <td className="acts">
                      <button type="button" aria-label={`Open row ${i + 1} as a plan`} onClick={() => open(plan)}>Open</button>
                      <button type="button" aria-label={`Copy row ${i + 1}`} onClick={() => change([...rows.slice(0, i + 1), { ...row, name: `${row.name} copy` }, ...rows.slice(i + 1)])}>Copy</button>
                      <button type="button" aria-label={`Remove row ${i + 1}`} onClick={() => change(rows.filter((_, j) => j !== i))}>Remove</button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </section>
    </main>
  );
}
