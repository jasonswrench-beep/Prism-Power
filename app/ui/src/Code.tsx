import { useEffect, useState } from 'react';
import { ask } from './core';
import { saveExport } from './files';
import { request, type Plan } from './plan';
import type { Tell } from './PlanView';

export function Code({ plan, tell }: { plan: Plan; tell: Tell }) {
  const [code, setCode] = useState('');
  const asking = JSON.stringify(request(plan));
  useEffect(() => {
    let current = true;
    void ask('r_code', JSON.parse(asking)).then((o) => current && setCode('ok' in o ? o.ok : `# ${o.errors[0]?.message ?? ''}`));
    return () => {
      current = false;
    };
  }, [asking]);
  return (
    <>
      <p className="sentence">Run this in R to check the answer outside Prism Power. It needs no packages.</p>
      <p className="row">
        <button type="button" className="main" onClick={() => void navigator.clipboard.writeText(code).then(() => tell('Copied.'), () => tell('The code couldn’t be copied. Select it and copy it instead.'))}>Copy the code</button>
        <button type="button" onClick={() => void saveExport('Prism Power check.R', new TextEncoder().encode(code)).then((done) => done && tell('Saved.'), (e: unknown) => tell(String(e)))}>Save as a file</button>
      </p>
      <pre tabIndex={0} aria-label="R code">{code}</pre>
    </>
  );
}
