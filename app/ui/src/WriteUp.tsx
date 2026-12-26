import type { Answer } from './core';
import type { Plan } from './plan';
import type { Tell } from './PlanView';
import { html, paragraph, plain, references, runs } from './paragraph';

function Marked({ text }: { text: string }) {
  return <>{runs(text).map((r, i) => (r.italic ? <em key={i}>{r.text}</em> : r.text))}</>;
}

/** Copies with italics for word processors, and as plain text for everything else. */
async function copy(parts: string[]) {
  const [rich, bare] = [parts.map((p) => `<p>${html(p)}</p>`).join(''), parts.map(plain).join('\n\n')];
  try {
    await navigator.clipboard.write([new ClipboardItem({ 'text/html': new Blob([rich], { type: 'text/html' }), 'text/plain': new Blob([bare], { type: 'text/plain' }) })]);
  } catch {
    await navigator.clipboard.writeText(bare);
  }
}

export function WriteUp({ plan, answer, version, tell }: { plan: Plan; answer: Answer; version: string; tell: Tell }) {
  const body = paragraph(plan, answer, version, new Date());
  const list = references(plan, answer, version);
  const put = (parts: string[]) => void copy(parts).then(() => tell('Copied.'), () => tell('The text couldn’t be copied. Select it and copy it instead.'));
  return (
    <div className="writeup">
      <p className="quote"><Marked text={body} /></p>
      <button type="button" className="main" onClick={() => put([body])}>Copy the paragraph</button>
      <h2>{list.length > 1 ? 'References' : 'Reference'}</h2>
      {list.map((r) => <p className="hanging" key={r}><Marked text={r} /></p>)}
      <button type="button" onClick={() => put(list)}>Copy the {list.length > 1 ? 'references' : 'reference'}</button>
      <p className="help">A starting point in APA style. Read it against your study, and change the wording to fit.</p>
    </div>
  );
}
