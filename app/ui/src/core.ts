// The one door between the interface and the core. In the app it uses Tauri's invoke; in a browser during development
// it asks the server in crates/prism-power-core/examples/serve.rs. Both run the same function.

export type Mode = 'a_priori' | 'achieved' | 'sensitivity' | 'criterion' | 'precision';
export type AxisName = 'total_n' | 'effect' | 'power' | 'alpha' | 'beta' | 'width';

export interface Curve {
  x: AxisName;
  y: AxisName;
  points: [number, number][];
  answer: [number, number];
}

export interface Answer {
  mode: Mode;
  n1: number;
  n2: number;
  total: number;
  df: number;
  d?: number;
  alpha?: number;
  power?: number;
  beta?: number;
  noncentrality?: number;
  critical_t: number;
  width?: number;
  curve: Curve;
}

export interface FieldError {
  field: string;
  message: string;
}

export type Outcome = { ok: Answer } | { errors: FieldError[] };

export async function ask(request: Record<string, unknown>): Promise<Outcome> {
  const stopped = (e: unknown): Outcome => {
    const errors = (e as { errors?: FieldError[] } | null)?.errors;
    return { errors: errors ?? [{ field: '', message: `The calculation couldn't run: ${e instanceof Error ? e.message : String(e)}` }] };
  };
  try {
    if ('__TAURI_INTERNALS__' in window) {
      const { invoke } = await import('@tauri-apps/api/core');
      return { ok: await invoke<Answer>('call', { cmd: 't_independent', args: request }) };
    }
    const response = await fetch('/api/t_independent', { method: 'POST', body: JSON.stringify(request) });
    const body: unknown = await response.json();
    return response.ok ? { ok: body as Answer } : stopped(body);
  } catch (e) {
    return stopped(e);
  }
}
