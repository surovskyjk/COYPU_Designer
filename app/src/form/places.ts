// Which field a path of the Rust side means, and what is written at it.
import type { Refusal } from '../api';
import type { Row } from './controls';
import { problemOf } from './controls';
import { nearest, pathText, type Path } from './path';

interface Place {
  row: Row;
  label: string;
  optional: boolean;
}

export class Places {
  private readonly places = new Map<string, Place>();

  /** `texts` holds what the user typed in fields that need a number, where it is none. */
  constructor(private readonly texts: ReadonlyMap<string, string>) {}

  /** Remembers a field and gives its element. `label` names it where it stands alone. */
  add(path: Path, row: Row, label: string, optional = false): HTMLElement {
    const key = pathText(path);
    this.places.set(key, { row, label, optional });
    const text = this.texts.get(key);
    if (text !== undefined) row.problem(problemOf(text));
    return row.element;
  }

  private find(path: string): Place | undefined {
    const key = nearest(this.places.keys(), path);
    return key === undefined ? undefined : this.places.get(key);
  }

  /** The fields that are needed when something is missing: of a group that is empty as a whole, those in it. */
  needed(missing: string[]): string[] {
    return missing.flatMap((path) => {
      if (this.find(path)) return [path];
      const inside = [...this.places].filter(([key, { optional }]) => !optional && nearest([path], key)).map(([key]) => key);
      return inside.length > 0 ? inside : [path];
    });
  }

  /** Marks the fields that are refused and those that are still needed. */
  mark(refusals: Refusal[], missing: string[]): void {
    const needed = new Set(this.needed(missing).map((path) => this.find(path)));
    for (const [path, place] of this.places) {
      // The field itself says what is wrong with a text that is no number.
      const text = this.texts.has(path);
      place.row.needed(needed.has(place) && !text);
      if (text) continue;
      const messages = refusals.filter((refusal) => this.find(refusal.path) === place).map(({ message }) => message);
      place.row.problem(messages.join('\n'));
    }
  }

  /** Every field with its label. */
  all(): { path: string; label: string }[] {
    return [...this.places].map(([path, { label }]) => ({ path, label }));
  }

  /** Shows the symbol of a field beside its label. */
  symbol(path: string, make: () => Node): void {
    this.places.get(path)?.row.symbol?.(make());
  }

  /** The label of the field that a path leads to. */
  label(path: string): string {
    return this.find(path)?.label ?? path;
  }

  focus(path: string): void {
    const control = this.find(path)?.row.control;
    control?.scrollIntoView({ block: 'center' });
    control?.focus();
  }
}
