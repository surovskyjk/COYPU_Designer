// What a page of the program gives to the frame around it.
export interface View {
  element: HTMLElement;
  /** New results of the chosen item have arrived. */
  outcome?: () => void;
  /** The name, the file or the mark for unsaved changes has changed. */
  head?: () => void;
}

export interface Frame {
  /** Shows another page. */
  go: (page: PageName) => void;
  /** Builds the page on the screen anew. */
  renew: () => void;
}

export type PageName = 'calculation' | 'sheet' | 'review' | 'methods' | 'examples' | 'about';
export type ViewFactory = (frame: Frame) => View;
