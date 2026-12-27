import { useEffect, useState } from 'react';
import { ask, type FieldError, type Found } from './core';
import { decimal, effectValue, parse, withPoint } from './format';
import { request, testOf, type, type Plan } from './plan';
import type { Field } from './tests';
import { MEASURES, toolsFor } from './tools';

/** Works out the effect size from what a study reports. */
export function ToolBox({ plan, change }: { plan: Plan; change: (p: Plan) => void }) {
  const tools = toolsFor(plan.test);
  const [id, setId] = useState(tools[0]!.id);
  const [typed, setTyped] = useState<Record<string, string>>({});
  const [open, setOpen] = useState(false);
  const [found, setFound] = useState<Found | null>(null);
  const [errors, setErrors] = useState<FieldError[]>([]);
  const tool = tools.find((t) => t.id === id)!;
  const test = testOf(plan);
  const text = (input: string) => typed[`${id}.${input}`] ?? tool.inputs.find((i) => i.id === input)?.start ?? '';
  const read = (t: string) => parse(t) ?? t;
  const ready = tool.inputs.every((i) => text(i.id).trim() !== '');
  const asking = JSON.stringify({
    tool: id,
    values: Object.fromEntries(tool.inputs.filter((i) => !i.list).map((i) => [i.id, read(text(i.id))])),
    lists: Object.fromEntries(tool.inputs.filter((i) => i.list).map((i) => [i.id, text(i.id).trim().split(/[\s;]+/).map((t) => read(t.replace(/,$/, '')))])),
    plan: request(plan),
  });

  useEffect(() => {
    let current = true;
    setFound(null);
    setErrors([]);
    if (open && ready) {
      void ask('effect', JSON.parse(asking)).then((o) => {
        if (!current) return;
        if ('ok' in o) setFound(o.ok);
        else setErrors(o.errors);
      });
    }
    return () => {
      current = false;
    };
  }, [asking, open, ready]);

  const effect = found?.fill.find(([k]) => k === 'effect')?.[1];
  const use = () => {
    let next = plan;
    for (const [field, v] of found!.fill) next = type(next, field as Field, String(Number(v.toFixed(4))));
    const says = tool.cautious?.(text) ?? '';
    // A value from a study's results has a study behind it.
    change({ ...next, cautious: says, source: says && ['smallest', 'rough'].includes(next.source) ? 'study' : next.source });
  };
  const loose = errors.find((e) => !tool.inputs.some((i) => i.id === e.field));
  return (
    <details className="fold tool" open={open} onToggle={(e) => setOpen(e.currentTarget.open)}>
      <summary>Work out the effect size</summary>
      <div className="field">
        <label htmlFor="tool">What do you have?</label>
        <select id="tool" value={id} onChange={(e) => setId(e.target.value)}>
          {[...new Set(tools.map((t) => t.group))].map((g) => (
            <optgroup key={g} label={g}>
              {tools.filter((t) => t.group === g).map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}
            </optgroup>
          ))}
        </select>
        {tool.help && <p className="help">{tool.help}</p>}
      </div>
      <div className="pairs">
        {tool.inputs.map((i) => {
          const wrong = ready ? errors.find((e) => e.field === i.id)?.message : undefined;
          const bad = wrong && withPoint(wrong, text(i.id));
          return (
            <div key={`${id}.${i.id}`} className={i.list || i.wide ? 'wide' : undefined}>
              <label htmlFor={`tool-${i.id}`}>{i.label}</label>
              <input id={`tool-${i.id}`} type="text" inputMode={i.list ? 'text' : 'decimal'} autoComplete="off" value={text(i.id)} aria-invalid={bad ? true : undefined} aria-describedby={bad ? `tool-${i.id}-bad` : undefined}
                onChange={(e) => setTyped({ ...typed, [`${id}.${i.id}`]: e.target.value })} />
              {bad && <p className="bad" id={`tool-${i.id}-bad`}>{bad}</p>}
            </div>
          );
        })}
      </div>
      <div aria-live="polite">
        {ready && loose && <p className="bad">{loose.message}</p>}
        {found && effect !== undefined && (
          <div className="found">
            <p><b>{test.effectName}: {effectValue(test, effect, 3)}</b></p>
            {found.also.length > 0 && <p className="help">Also: {found.also.map(([k, v]) => `${MEASURES[k] ?? k} = ${decimal(v, 3).replace(/^-/, '−')}`).join(', ')}</p>}
            <button type="button" className="main" onClick={use}>Use this effect size</button>
          </div>
        )}
      </div>
    </details>
  );
}
