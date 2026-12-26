import { parse } from './format';
import { testOf, text, type, type Plan } from './plan';
import { ADJUSTMENTS, TERMS, words, type Field } from './tests';

/** The choices for a box that is a list, or undefined for one that is typed in. */
export function choices(plan: Plan, f: Field): { id: string; name: string }[] | undefined {
  if (f === 'adjustment') return ADJUSTMENTS;
  // Without a third factor its effects aren't offered, except one already chosen.
  if (f === 'term') return TERMS.filter((t) => !t.id.includes('c') || parse(text(plan, 'levels_c')) !== 1 || t.id === text(plan, f));
  return undefined;
}

/** Labeled boxes, each with its help and any problem. */
export function Boxes({ plan, change, fields, problem }: { plan: Plan; change: (p: Plan) => void; fields: Field[]; problem: (f: Field) => string | undefined }) {
  return (
    <>
      {fields.map((f) => {
        const bad = problem(f);
        const { label, help } = words(testOf(plan), f);
        const options = choices(plan, f);
        const box = {
          id: f,
          value: text(plan, f),
          'aria-invalid': bad ? true : undefined,
          'aria-describedby': bad ? `${f}-bad ${f}-help` : `${f}-help`,
          onChange: (e: { target: { value: string } }) => change(type(plan, f, e.target.value)),
        };
        return (
          <div className="field" key={f}>
            <label htmlFor={f}>{label}</label>
            {options ? <select {...box}>{options.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}</select> : <input {...box} type="text" inputMode="decimal" autoComplete="off" />}
            {bad && <p className="bad" id={`${f}-bad`}>{bad}</p>}
            <p className="help" id={`${f}-help`}>{help}</p>
          </div>
        );
      })}
    </>
  );
}
