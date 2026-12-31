// The Rust side as the page sees it. The page has no access to files and no network: these commands are all it can do,
// and none of them takes or gives a path.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type Language = 'en' | 'cs' | 'de';
export type Theme = 'light' | 'paper' | 'dark' | 'contrast' | 'system';
export type Accent = 'blue' | 'teal' | 'violet' | 'graphite';
export type PartName = 'substructure' | 'track' | 'welded_rail';

/** JSON of the exchange format. A calculation may be unfinished, so nothing in it is taken for granted. */
export type Json = string | number | boolean | Json[] | { [key: string]: Json | undefined };
export type JsonObject = { [key: string]: Json | undefined };

export interface Refusal {
  path: string;
  message: string;
}

export interface Alignment {
  id: string;
  station_start_m: number;
  station_end_m: number;
}

export interface Item {
  name?: string;
  element?: { id: string; alignment: Alignment };
  substructure?: JsonObject;
  track?: JsonObject;
  welded_rail?: JsonObject;
  limits?: JsonObject[];
}

export interface CalculationFile {
  format: string;
  version: number;
  id: string;
  name: string;
  application: { name: string; version: string };
  project?: { id: string; name?: string; revision: number };
  sources?: { name: string; sha256: string }[];
  items: Item[];
}

export interface Opened {
  calculation: CalculationFile;
  file_name: string | null;
}

/** An element of MathML as data. */
export interface MathNode {
  tag: string;
  attributes?: Record<string, string>;
  text?: string;
  nodes?: MathNode[];
}

export interface Maths {
  mathml: MathNode;
  latex: string;
  text: string;
}

export interface Definition {
  symbol: Maths;
  meaning: string;
  formula?: Maths;
}

export type Origin =
  | { type: 'input'; field: string }
  | { type: 'fixed' }
  | { type: 'formula'; shown: Maths; inserted: Maths; helpers?: Definition[]; same: boolean }
  | {
      type: 'sum';
      shown: Maths;
      terms: Definition[];
      helpers?: Definition[];
      table: { columns: Maths[]; rows: Maths[][]; rest?: { count: number; sum: Maths } };
      same: boolean;
    }
  | { type: 'greatest'; shown: Maths; inserted: Maths; same: boolean }
  | { type: 'numeric'; how: string };

export interface Step {
  symbol: Maths;
  meaning: string;
  place?: string;
  value: Maths;
  origin: Origin;
  from: number[];
}

export interface Law {
  symbol: Maths;
  meaning: string;
  formula?: Maths;
  how?: string;
  symbols: { symbol: Maths; meaning: string; unit: string }[];
}

export interface Method {
  id: string;
  title: string;
  laws: Law[];
  remark?: string;
  source: string;
  validity: string;
}

/** A method in the list of all; its identifier is unique within its calculation only. */
export interface ListedMethod extends Method {
  part: PartName;
}

export interface Sheet {
  type: PartName;
  methods: Method[];
  steps: Step[];
  results: { key: string; step: number }[];
  same: boolean;
}

/** A result as the reports show it. The page formats no result itself. */
export interface ShownResult {
  key: string;
  label: string;
  value: string;
  place?: string;
}

export interface Surfaces {
  /** False while the kinds of the layers contradict their order. */
  in_order: boolean;
  from_bottom: (string | null)[];
}

export interface Part {
  type: PartName;
  missing: string[];
  refusals: Refusal[];
  calculation?: { notes: string[]; results: { key: string; position?: { along_rail_m: number } }[] };
  /** The names of the surfaces between the layers, the lowest first; of the layers alone. */
  surfaces?: Surfaces;
  shown: ShownResult[];
  sheet?: Sheet;
}

export type Status = 'passed' | 'not_passed' | 'not_checked';

export interface Check {
  /** The number of the limit in the item. */
  number: number;
  result: string;
  kind: 'max' | 'min';
  /** The used share of the limit, 1 for all of it. */
  utilisation?: number;
  shown_value: string;
  shown_limit: string;
  shown_share: string;
  status: Status;
  source?: string;
  note?: string;
  warning?: string;
}

export interface Outcome {
  /** None while something is unfinished or refused. */
  status?: Status;
  parts: Part[];
  checks: Check[];
  without_limit: string[];
  /** The results that can have a limit, with the units for it; the unit of the result is the first. */
  can_have_limit: { key: string; label: string; units: string[] }[];
  refusals: Refusal[];
  missing: string[];
}

export interface Example {
  id: string;
  group: 'easy' | 'published';
  title: string;
  hint?: string;
  source?: string;
  note?: string;
  chosen: string[];
  item: Item;
  comparisons: {
    result: string;
    label: string;
    passed: boolean;
    shown: { expected: string; calculated: string; difference: string; tolerance: string };
  }[];
  passed: boolean;
}

export type FailureCode =
  | 'refused'
  | 'unknown_document'
  | 'read'
  | 'write'
  | 'changed_on_disk'
  | 'exists'
  | 'is_open'
  | 'dialog';

export interface Failure {
  code: FailureCode;
  detail: string;
  refusals: Refusal[];
}

export type ExportKind = 'sheet_latex' | 'sheet_markdown' | 'input' | 'result' | 'report';

export interface Settings {
  /** None until the user has chosen one. */
  language: Language | null;
  theme: Theme;
  accent: Accent;
}

export interface Start {
  version: string;
  settings: Settings;
  opened: Opened | null;
  failure: Failure | null;
}

export function isFailure(error: unknown): error is Failure {
  return typeof error === 'object' && error !== null && 'code' in error && 'refusals' in error;
}

export const api = {
  start: () => invoke<Start>('start'),
  saveSettings: (settings: Settings) => invoke<void>('save_settings', { settings }),
  create: (name: string) => invoke<Opened>('new_calculation', { name }),
  open: (language: Language) => invoke<Opened | null>('open_calculation', { language }),
  save: (calculation: CalculationFile, elsewhere: boolean, replaceChanged: boolean, language: Language) =>
    invoke<Opened | null>('save_calculation', { calculation, elsewhere, replaceChanged, language }),
  setChanged: (changed: boolean) => invoke<void>('set_changed', { changed }),
  closeWindow: () => invoke<void>('close_window'),
  evaluate: (item: Item, language: Language) => invoke<Outcome>('evaluate_item', { item, language }),
  review: (items: Item[], language: Language) => invoke<Outcome[]>('review', { items, language }),
  methods: (language: Language) => invoke<ListedMethod[]>('methods', { language }),
  examples: (language: Language) => invoke<Example[]>('examples', { language }),
  export: (calculation: CalculationFile, kind: ExportKind, language: Language) =>
    invoke<{ file_name: string; left_out: number } | null>('export', { calculation, kind, language }),
  onCloseRequested: (handler: () => void) => listen('close-requested', handler),
};
