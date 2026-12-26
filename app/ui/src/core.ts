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
  test: string;
  mode: Mode;
  /** The first group, or each group where `cells` is more than 1. */
  n1: number;
  n2?: number;
  cells: number;
  total: number;
  effect?: number;
  /** Sensitivity: the detectable effect on the other side of the comparison value. */
  effect_below?: number;
  alpha?: number;
  power?: number;
  beta?: number;
  width?: number;
  /** Sample size: from this total on, power no longer dips below the target. */
  steady_total?: number;
  stats: [string, number][];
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
      return { ok: await invoke<Answer>('call', { cmd: 'analyze', args: request }) };
    }
    const response = await fetch('/api/analyze', { method: 'POST', body: JSON.stringify(request) });
    const body: unknown = await response.json();
    return response.ok ? { ok: body as Answer } : stopped(body);
  } catch (e) {
    return stopped(e);
  }
}
