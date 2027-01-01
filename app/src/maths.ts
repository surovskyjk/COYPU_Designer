// Formulas on the page. They come as data from the Rust side, and only the elements and attributes listed here are made.
import type { MathNode, Maths } from './api';
import { h } from './dom';
import { shown } from './i18n';

const MATHML = 'http://www.w3.org/1998/Math/MathML';

/** The same list as `mathml::TAGS` in `crates/sheet`; a test compares them. */
export const TAGS = ['math', 'mrow', 'mi', 'mn', 'mo', 'mtext', 'mfrac', 'msqrt', 'mroot', 'msup', 'msub', 'munder', 'mspace'];
/** The same as `mathml::ATTRIBUTES`, and `displaystyle` for the equations made here. */
export const ATTRIBUTES = ['display', 'alttext', 'form', 'fence', 'lspace', 'rspace', 'mathvariant', 'stretchy', 'displaystyle'];

function make(node: MathNode): Element {
  if (!TAGS.includes(node.tag)) throw new Error(`unknown element in a formula: ${node.tag}`);
  const element = document.createElementNS(MATHML, node.tag);
  for (const [name, value] of Object.entries(node.attributes ?? {})) {
    if (!ATTRIBUTES.includes(name)) throw new Error(`unknown attribute in a formula: ${name}`);
    element.setAttribute(name, value);
  }
  if (node.text !== undefined) element.textContent = node.tag === 'mn' ? shown(node.text) : node.text;
  element.append(...(node.nodes ?? []).map(make));
  return element;
}

/** A formula inside a line of text. */
export function maths(formula: Maths): Element {
  return make(formula.mathml);
}

const operator = (text: string): MathNode => ({ tag: 'mo', text });

function row(formula: Maths): MathNode {
  return { tag: 'mrow', nodes: formula.mathml.nodes ?? [] };
}

/** `first = second = …`, each part beginning with its sign of equality, so that a long one can go on in the next line. */
export function equation(parts: Maths[]): HTMLElement {
  const [left, ...others] = parts;
  const display = (nodes: MathNode[], alttext: string) => make({ tag: 'math', attributes: { displaystyle: 'true', alttext }, nodes });
  const pieces = others.map((part, i) => {
    const before = [...(i === 0 && left ? [row(left)] : []), operator('=')];
    const text = `${i === 0 ? `${left?.text ?? ''} ` : ''}=`;
    if (i < others.length - 1) return h('span', { class: 'part' }, display([...before, row(part)], `${text} ${part.text}`));
    // The result stands alone, so that it can be underlined without the sign.
    return h('span', { class: 'result' }, display(before, text), h('span', { class: 'number' }, display([row(part)], part.text)));
  });
  return h('div', { class: 'equation' }, pieces);
}

/** The equation in LaTeX. */
export function latex(parts: Maths[]): string {
  return parts.map((part) => part.latex.trim()).join(' = ');
}

/** The equation as MathML text, which word processors take from the clipboard. */
export function mathml(parts: Maths[]): string {
  const nodes = parts.flatMap((part, i) => [...(i > 0 ? [operator('=')] : []), row(part)]);
  const element = make({ tag: 'math', attributes: { display: 'block' }, nodes });
  return new XMLSerializer().serializeToString(element);
}
