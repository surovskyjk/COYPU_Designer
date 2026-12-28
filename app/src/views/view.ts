// What a page of the program gives to the frame around it.
import type { Language, Theme } from '../api';

export interface View {
  element: HTMLElement;
  /** The groups of commands that this page adds to the ribbon. */
  commands?: HTMLElement[];
  /** New results of the chosen item have arrived. */
  outcome?: () => void;
}

export interface Frame {
  /** Shows another page. */
  go: (page: PageName) => void;
  /** Builds the page on the screen anew. */
  renew: () => void;
  /** Changes the language or the colours, and remembers them. */
  set: (change: { language?: Language; theme?: Theme }) => void;
}

export type PageName = 'calculation' | 'sheet' | 'review' | 'methods' | 'examples' | 'settings';
export type ViewFactory = (frame: Frame) => View;
