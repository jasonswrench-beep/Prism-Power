import { useEffect, useRef, useState } from 'react';
import { inApp } from '../core';
import type { Plan } from '../plan';
import { TESTS } from '../tests';
import { blocks, inline } from './markdown';
import { examplePlan, found, TEST_HELP, titleOf } from './pages';

const files = import.meta.glob<string>('./pages/*.md', { query: '?raw', import: 'default', eager: true });
/** The written pages, in the order of their file names, which begin with a number. */
const PAGES = Object.keys(files).sort().map((path) => ({ id: path.replace(/^.*\/\d+-|\.md$/g, ''), text: files[path]! }));

const LIST = [
  ...PAGES.map((p) => ({ id: p.id, title: titleOf(p.text), family: 'Guide', text: p.text })),
  ...TESTS.map((t) => ({ id: t.id, title: t.name, family: t.family, text: JSON.stringify(TEST_HELP[t.id]) })),
];
export const FIRST = PAGES[0]!.id;

export function Help({ page, open, close, tryIt, version }: { page: string; open: (page: string) => void; close: () => void; tryIt: (plan: Plan) => void; version: string }) {
  const [wanted, setWanted] = useState('');
  const top = useRef<HTMLElement>(null);
  const shown = LIST.filter((p) => found(wanted, `${p.title} ${p.text}`));
  const test = TESTS.find((t) => t.id === page);

  useEffect(() => {
    top.current?.scrollTo(0, 0);
    top.current?.focus();
  }, [page]);

  const follow = (to: string) => {
    if (to.startsWith('page:')) return open(to.slice(5));
    if (!inApp()) return void window.open(to, '_blank', 'noreferrer');
    void import('@tauri-apps/plugin-opener').then((o) => o.openUrl(to));
  };

  return (
    <main className="helping">
      <nav className="card contents" aria-label="Help pages">
        <input type="search" aria-label="Search the help" placeholder="Search the help" value={wanted} onChange={(e) => setWanted(e.target.value)} />
        {shown.length === 0 && <p className="help">No page mentions that.</p>}
        {[...new Set(shown.map((p) => p.family))].map((family) => (
          <section key={family}>
            <h2>{family}</h2>
            {shown.filter((p) => p.family === family).map((p) => (
              <button type="button" key={p.id} aria-current={p.id === page ? 'page' : undefined} onClick={() => open(p.id)}>{p.title}</button>
            ))}
          </section>
        ))}
        <p className="help">Prism Power {version}, by Jason S. Wrench. Apache License 2.0.</p>
      </nav>
      <article className="card page" ref={top} tabIndex={-1} aria-labelledby="page-title">
        <p className="row"><button type="button" onClick={close}>Close help</button></p>
        <h2 id="page-title">{LIST.find((p) => p.id === page)!.title}</h2>
        {test ? <TestPage id={test.id} tryIt={tryIt} follow={follow} /> : blocks(PAGES.find((p) => p.id === page)!.text, follow)}
      </article>
    </main>
  );
}

function TestPage({ id, tryIt, follow }: { id: string; tryIt: (plan: Plan) => void; follow: (to: string) => void }) {
  const { use, effect, assumes, example } = TEST_HELP[id]!;
  return (
    <>
      <p>{inline(use, follow)}</p>
      <h3>The effect size</h3>
      <p>{inline(effect, follow)}</p>
      <p>{inline('For help choosing one, see [Choosing an effect size](page:effects).', follow)}</p>
      <h3>What the test assumes</h3>
      <ul>{assumes.map((a) => <li key={a}>{inline(a, follow)}</li>)}</ul>
      <h3>A worked example</h3>
      <p>{inline(example.story, follow)}</p>
      <p><b>Answer:</b> {inline(example.answer, follow)}</p>
      <p><button type="button" className="main" onClick={() => tryIt(examplePlan(id))}>Open this example</button></p>
    </>
  );
}
