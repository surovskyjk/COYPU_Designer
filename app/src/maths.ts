// Formulas on the page. They come as data from the Rust side, and only the elements and attributes listed here are made.
import type { MathNode, Maths } from './api';
import { h } from './dom';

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
  if (node.text !== undefined) element.textContent = node.text;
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
  const pieces = others.map((part, i) => {
    const nodes = [...(i === 0 && left ? [row(left)] : []), operator('='), row(part)];
    const text = `${i === 0 ? `${left?.text ?? ''} ` : ''}= ${part.text}`;
    const last = i === others.length - 1;
    const node = { tag: 'math', attributes: { displaystyle: 'true', alttext: text }, nodes };
    return h('span', { class: last ? 'result' : 'part' }, make(node));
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
