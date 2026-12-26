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
  /** The alpha for all the tests together, where `alpha` is one test's share of it. */
  alpha_overall?: number;
  /** How many to recruit so that enough remain after dropout. */
  recruit?: { n1: number; n2?: number; total: number };
  stats: [string, number][];
  /** Left out of batches. */
  curve?: Curve;
}

export interface FieldError {
  field: string;
  message: string;
}

export type Outcome<T> = { ok: T } | { errors: FieldError[] };

/** A grid of answers around a plan. */
export interface Table {
  rows_are: Measure;
  columns_are: Measure;
  cells_are: Measure;
  rows: number[];
  columns: number[];
  cells: (number | null)[][];
  row: number;
  column: number;
}
export type Measure = AxisName | 'confidence';

export interface Found {
  /** Values for the plan's boxes. */
  fill: [string, number][];
  /** The same effect in other measures. */
  also: [string, number][];
}

interface Commands {
  version: string;
  analyze: Answer;
  table: Table;
  effect: Found;
  r_code: string;
  batch: Outcome<Answer>[];
}

export const inApp = () => '__TAURI_INTERNALS__' in window;

export async function ask<C extends keyof Commands>(cmd: C, args: unknown): Promise<Outcome<Commands[C]>> {
  const stopped = (e: unknown): { errors: FieldError[] } => {
    const errors = (e as { errors?: FieldError[] } | null)?.errors;
    return { errors: errors ?? [{ field: '', message: `The calculation couldn't run: ${e instanceof Error ? e.message : String(e)}` }] };
  };
  try {
    if (inApp()) {
      const { invoke } = await import('@tauri-apps/api/core');
      return { ok: await invoke<Commands[C]>('call', { cmd, args }) };
    }
    const response = await fetch(`/api/${cmd}`, { method: 'POST', body: JSON.stringify(args) });
    const body: unknown = await response.json();
    return response.ok ? { ok: body as Commands[C] } : stopped(body);
  } catch (e) {
    return stopped(e);
  }
}
