import { useEffect, useState } from 'react';
import { ask, type Table } from './core';
import { axisTitle, axisValue } from './format';
import { request, testOf, type Plan } from './plan';

/** The same plan with other effects, sizes and targets. */
export function Scenarios({ plan }: { plan: Plan }) {
  const [table, setTable] = useState<Table | null>(null);
  const [failed, setFailed] = useState('');
  const test = testOf(plan);
  const asking = JSON.stringify(request(plan));
  useEffect(() => {
    let current = true;
    setTable(null);
    void ask('table', JSON.parse(asking)).then((o) => {
      if (!current) return;
      if ('ok' in o) setTable(o.ok);
      else setFailed(o.errors[0]?.message ?? '');
    });
    return () => {
      current = false;
    };
  }, [asking]);
  if (failed) return <p className="bad">{failed}</p>;
  if (!table) return <p className="help">Working…</p>;
  const title = (m: Table['cells_are']) => axisTitle(test, m).replace(/ \(chance.*/, '');
  return (
    <>
      <p className="sentence">{title(table.cells_are)} for other plans like this one. Yours is marked.</p>
      <div className="numbers tall" tabIndex={0} role="region" aria-label="Other plans">
        <table className="grid">
          <thead>
            <tr>
              <td />
              <th scope="colgroup" colSpan={table.columns.length}>{title(table.columns_are)}</th>
            </tr>
            <tr>
              <th scope="col">{title(table.rows_are)}</th>
              {table.columns.map((c, j) => <th scope="col" key={c} className={j === table.column ? 'own' : undefined}>{axisValue(test, table.columns_are, c)}</th>)}
            </tr>
          </thead>
          <tbody>
            {table.rows.map((r, i) => (
              <tr key={r}>
                <th scope="row" className={i === table.row ? 'own' : undefined}>{axisValue(test, table.rows_are, r)}</th>
                {table.cells[i]!.map((v, j) => {
                  const own = i === table.row && j === table.column;
                  return <td key={j} className={own ? 'here' : undefined}>{v === null ? '–' : axisValue(test, table.cells_are, v)}{own && <span className="unseen"> (your plan)</span>}</td>;
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {table.cells.flat().includes(null) && <p className="help">A dash means there is no answer for that combination, or it is too large to calculate.</p>}
    </>
  );
}
