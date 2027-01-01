// What a page of the program gives to the frame around it.
import type { Accent, Language, Theme } from '../api';

export interface View {
  element: HTMLElement;
  /** The groups of commands that this page adds to the ribbon. */
  commands?: HTMLElement[];
  /** What only the field for commands offers, besides the commands of the ribbon. */
  actions?: { label: string; run: () => void }[];
  /** The element now stands in the window, so it has a size and a field in it can take the keyboard. */
  shown?: () => void;
  /** New results of the chosen item have arrived. */
  outcome?: () => void;
}

export interface Frame {
  /** Shows another page. */
  go: (page: PageName) => void;
  /** Builds the page on the screen anew. */
  renew: () => void;
  /** Changes the language or the colours, and remembers them. */
  set: (change: { language?: Language; theme?: Theme; accent?: Accent }) => void;
}

export type PageName = 'calculation' | 'review' | 'sheet' | 'methods' | 'examples';
export type ViewFactory = (frame: Frame) => View;
