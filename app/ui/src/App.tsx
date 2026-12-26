import { useCallback, useEffect, useRef, useState } from 'react';
import icon from './assets/PrismPower.svg';
import { Batch } from './Batch';
import { ask, inApp } from './core';
import { forget, openedWith, openWork, read, saveWork, write, type Opened, type Work } from './files';
import { newPlan, testOf } from './plan';
import { PlanView } from './PlanView';

const empty = (): Work => ({ plan: newPlan(), batch: [] });

export function App() {
  const [work, setWork] = useState(empty);
  const [saved, setSaved] = useState(() => JSON.stringify(empty()));
  const [name, setName] = useState('');
  const [view, setView] = useState<'plan' | 'batch'>('plan');
  const [version, setVersion] = useState('');
  const [message, setMessage] = useState('');
  const [leaving, setLeaving] = useState<(() => void) | null>(null);
  const changed = JSON.stringify(work) !== saved;
  const tell = useCallback((m: string) => setMessage(m), []);

  useEffect(() => {
    if (message === '') return;
    const t = window.setTimeout(() => setMessage(''), 4000);
    return () => window.clearTimeout(t);
  }, [message]);

  const show = useCallback((file: Opened | null) => {
    if (!file) return;
    try {
      const next = read(file.text);
      setWork(next);
      setSaved(JSON.stringify(next));
      setName(file.name);
      setView('plan');
    } catch (e) {
      void forget(); // a file that couldn't be read must not be saved over
      setName('');
      setMessage((e as Error).message);
    }
  }, []);

  useEffect(() => {
    void ask('version', null).then((o) => 'ok' in o && setVersion(o.ok));
    void openedWith().then(show, (e: unknown) => setMessage(String(e)));
  }, [show]);

  const save = async (elsewhere: boolean): Promise<boolean> => {
    try {
      const file = await saveWork(write(work, version), elsewhere);
      if (file === null) return false;
      setSaved(JSON.stringify(work));
      setName(file);
      setMessage('Saved.');
      return true;
    } catch (e) {
      setMessage(String(e));
      return false;
    }
  };
  /** Goes on at once when there is nothing to lose, and asks first when there is. */
  const guard = (go: () => void) => (changed ? setLeaving(() => go) : go());
  const open = () => guard(() => void openWork().then(show, (e: unknown) => setMessage(String(e))));
  const start = () =>
    guard(() => {
      void forget();
      setWork(empty());
      setSaved(JSON.stringify(empty()));
      setName('');
    });

  // The newest version of each action, for listeners that are set up once.
  const now = useRef({ save, open, start, changed });
  now.current = { save, open, start, changed };
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      // Reloading the page would throw the work away.
      if (inApp() && (e.key === 'F5' || (e.ctrlKey && e.key.toLowerCase() === 'r'))) return e.preventDefault();
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      const act = { s: () => void now.current.save(e.shiftKey), o: now.current.open, n: now.current.start }[e.key.toLowerCase()];
      if (!act || document.querySelector('dialog[open]')) return;
      e.preventDefault();
      act();
    };
    window.addEventListener('keydown', keys);
    let stop: (() => void) | undefined;
    if (inApp()) {
      void import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
        const w = getCurrentWindow();
        stop = await w.onCloseRequested((e) => {
          if (!now.current.changed) return;
          e.preventDefault();
          setLeaving(() => () => void w.destroy());
        });
      });
    }
    return () => {
      window.removeEventListener('keydown', keys);
      stop?.();
    };
  }, []);

  return (
    <div className="app">
      <header className="titlebar">
        <img src={icon} alt="" />
        <h1>Prism Power</h1>
        <nav aria-label="View">
          <button type="button" aria-pressed={view === 'plan'} onClick={() => setView('plan')}>Plan</button>
          <button type="button" aria-pressed={view === 'batch'} onClick={() => setView('batch')}>Batch{work.batch.length > 0 ? ` (${work.batch.length})` : ''}</button>
        </nav>
        <span className="file">{name}{changed && name ? ' (unsaved changes)' : ''}</span>
        <button type="button" title="Ctrl+N" onClick={start}>New</button>
        <button type="button" title="Ctrl+O" onClick={open}>Open</button>
        <button type="button" title="Ctrl+S" onClick={() => void save(false)}>Save</button>
        <button type="button" title="Ctrl+Shift+S" onClick={() => void save(true)}>Save as</button>
      </header>
      {view === 'plan' ? (
        <PlanView
          plan={work.plan}
          change={(plan) => setWork({ ...work, plan })}
          version={version}
          tell={tell}
          add={() => {
            setWork({ ...work, batch: [...work.batch, { name: testOf(work.plan).name, plan: work.plan }] });
            setMessage('Added to the batch table.');
          }}
        />
      ) : (
        <Batch
          rows={work.batch}
          change={(batch) => setWork({ ...work, batch })}
          tell={tell}
          open={(plan) => {
            setWork({ ...work, plan });
            setView('plan');
          }}
        />
      )}
      <p className={message ? 'toast on' : 'toast'} role="status">{message}</p>
      {leaving && (
        <Unsaved
          cancel={() => setLeaving(null)}
          drop={() => {
            setLeaving(null);
            leaving();
          }}
          keep={() => {
            setLeaving(null);
            void save(false).then((done) => done && leaving());
          }}
        />
      )}
    </div>
  );
}

function Unsaved({ cancel, drop, keep }: { cancel: () => void; drop: () => void; keep: () => void }) {
  const box = useRef<HTMLDialogElement>(null);
  useEffect(() => box.current?.showModal(), []);
  return (
    <dialog ref={box} aria-labelledby="unsaved" onCancel={cancel}>
      <h2 id="unsaved">Save your changes first?</h2>
      <p>Your plan or batch table has changes that aren’t saved.</p>
      <p className="row">
        <button type="button" className="main" onClick={keep}>Save</button>
        <button type="button" onClick={drop}>Don’t save</button>
        <button type="button" onClick={cancel}>Cancel</button>
      </p>
    </dialog>
  );
}
