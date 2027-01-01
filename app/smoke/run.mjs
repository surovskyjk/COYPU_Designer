// Runs the real app from start to finish: its window, its page, its commands and its files. Only the file dialogs are
// answered by this script, which the feature "scripted-dialogs" makes possible.
//
//   npx tauri build --debug --no-bundle --features scripted-dialogs
//   xvfb-run -a npm run smoke -- [folder for pictures]
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { open } from './window.mjs';

const windows = process.platform === 'win32';
const root = fileURLToPath(new URL('../..', import.meta.url));
const app = join(root, 'target', 'debug', `coypu-designer-app${windows ? '.exe' : ''}`);
const pictures = process.argv[2];
const folder = mkdtempSync(join(tmpdir(), 'coypu-designer-smoke-'));
const answers = join(folder, 'answers');
const calculation = join(folder, 'line.coypud');
// The settings of whoever runs this stay as they are.
const env = {
  ...process.env,
  COYPU_DESIGNER_ANSWERS: answers,
  XDG_CONFIG_HOME: join(folder, 'config'),
  XDG_DATA_HOME: join(folder, 'data'),
  XDG_CACHE_HOME: join(folder, 'cache'),
  // Its files would be written after the window has closed.
  MESA_SHADER_CACHE_DISABLE: 'true',
  LANG: 'en_GB.UTF-8',
  LANGUAGE: 'en',
};

const wait = (ms) => new Promise((done) => setTimeout(done, ms));

function check(condition, message) {
  if (!condition) throw new Error(message);
  console.log(`ok  ${message}`);
}

class Page {
  static async open(args) {
    const page = new Page();
    page.window = await open(app, args, env);
    await page.until('the page is there', () => document.querySelector('.panel') !== null);
    return page;
  }

  run(script, ...args) {
    return this.window.run(script, ...args);
  }

  async until(message, script, ...args) {
    for (let i = 0; i < 100; i += 1) {
      if (await this.run(script, ...args)) return console.log(`ok  ${message}`);
      await wait(50);
    }
    const text = await this.run(() => document.body.innerText);
    throw new Error(`not seen: ${message}\n${text}`);
  }

  /** Waits for a text on the page. */
  sees(text, within = 'body') {
    const found = (text, within) => (document.querySelector(within)?.innerText ?? document.querySelector(within)?.textContent)?.includes(text) ?? false;
    return this.until(`"${text}"`, found, text, within);
  }

  /** Presses the button with this name, as the user would. In a window, that of the window. */
  async press(name, within = 'body') {
    const find = (name, within) =>
      [...(document.querySelector('dialog') ?? document.querySelector(within)).querySelectorAll('button')].find((button) =>
        [...button.innerText.split('\n'), button.ariaLabel].some((text) => text?.trim() === name),
      ) ?? null;
    if (!(await this.window.click(find, name, within))) throw new Error(`no button "${name}"`);
  }

  /** Types into the field with this label. */
  async type(label, text) {
    const find = (label) => {
      const found = [...(document.querySelector('dialog') ?? document).querySelectorAll('label')].find((element) => element.innerText.trim() === label);
      return found ? document.getElementById(found.htmlFor) : null;
    };
    if (!(await this.window.write(find, label, text))) throw new Error(`no field "${label}"`);
    // A text is checked when its field is left.
    await this.run(() => document.activeElement.blur());
  }

  async picture(name) {
    if (!pictures) return;
    mkdirSync(pictures, { recursive: true });
    writeFileSync(join(pictures, `${name}.png`), await this.window.picture());
  }

  close() {
    return this.window.close();
  }
}

const answer = (...lines) => writeFileSync(answers, `${lines.join('\n')}\n`);
const read = (path) => JSON.parse(readFileSync(path, 'utf8'));

/** The web view still writes into its cache while it ends. */
async function remove(folder) {
  for (let i = 0; i < 50; i += 1) {
    try {
      return rmSync(folder, { recursive: true, force: true });
    } catch {
      await wait(100);
    }
  }
  console.log(`left behind: ${folder}`);
}

let page = null;

async function main() {
  copyFileSync(join(root, 'examples', 'track-section.coypud'), calculation);
  const { id } = read(calculation);

  // The program starts with a calculation, as when a user opens it from a folder.
  page = await Page.open([calculation]);
  await page.sees('line.coypud');
  const room = await page.run(() => ({ inside: [innerWidth, innerHeight], usable: [screen.availWidth, screen.availHeight] }));
  console.log(`the window has ${room.inside.join(' × ')} on a usable screen of ${room.usable.join(' × ')}`);
  check(room.inside.every((size, i) => size < room.usable[i]), 'the first window fits the usable screen');
  await page.sees('106.4 MPa', '.result.active');
  await page.sees('km 1.200–1.450');
  await page.sees('−2.46 m');
  await page.sees('1 of 3 limits is not kept', '.tree');
  const formulas = await page.run(() => ({
    made: document.querySelectorAll('.derivation math').length,
    same: document.querySelectorAll('.derivation .mark.ok').length,
    differs: document.querySelectorAll('.mark.error').length,
    fraction: document.querySelector('.final mfrac')?.getBoundingClientRect().height ?? 0,
    line: document.querySelector('.final mi')?.getBoundingClientRect().height ?? 0,
    fonts: [...document.fonts].filter(({ status }) => status === 'loaded').map(({ family }) => family.replaceAll('"', '')),
  }));
  check(formulas.made > 20, 'the steps have formulas');
  check(formulas.same > 3 && formulas.differs === 0, 'every step came out the same when worked out again');
  check(formulas.fraction > 1.5 * formulas.line, 'a fraction is set as a fraction');
  check(['IBM Plex Sans', 'STIX Two Math'].every((name) => formulas.fonts.includes(name)), 'the letters of the program are loaded');
  await page.picture('calculation');

  // A link to an earlier step scrolls the steps, and not the window with its commands.
  await page.run(() => [...document.querySelectorAll('.where .follow')].findLast(({ innerText }) => innerText.startsWith('(')).click());
  const top = () => [document.querySelector('.head').getBoundingClientRect().top, document.documentElement.scrollHeight - innerHeight].join();
  check((await page.run(top)) === '0,0', 'the commands stay in their place');

  // A change of the user changes the results.
  await page.type('Second moment of area', '3038,3');
  await page.sees('Changes not saved');
  await page.until('another stress', () => !document.querySelector('.result.active')?.innerText.includes('106.4 MPa'));
  await page.type('Second moment of area', '3038x');
  await page.sees('“3038x” is not a number.');
  await page.type('Second moment of area', '3,038');
  await page.sees('“3,038” can be read in two ways. Write 3038 or 3.038.');
  await page.type('Second moment of area', '3000 + 38,3');

  // What was typed can be taken back and made again.
  const inertia = () => page.run(() => document.getElementById([...document.querySelectorAll('label')].find(({ innerText }) => innerText === 'Second moment of area').htmlFor).value);
  const before = await inertia();
  check(before === '3038.3', 'a sum gives place to its result');
  // The buttons and the line at the bottom name the change.
  await page.press('Undo (Ctrl Z): Second moment of area');
  check((await inertia()) !== before, 'a change is taken back');
  await page.sees('Undone: Second moment of area', '.status');
  await page.press('Redo (Ctrl Y): Second moment of area');
  check((await inertia()) === before, 'and made again');

  // Several wheels come at once, and the small section shows them.
  await page.until('the section is drawn again', () => document.querySelector('.section-drawing .force') !== null);
  const wheels = await page.run(() => document.querySelectorAll('.section-drawing .force').length);
  await page.press('Add several wheels…');
  await page.type('Number of wheels', '2');
  await page.type('Position of the first one', '20');
  await page.type('Distance between them', '1.8');
  await page.press('Add');
  await page.sees('This is still needed.', 'dialog');
  await page.type('Load', '100');
  await page.picture('wheels');
  await page.press('Add');
  const drawn = (count) => document.querySelectorAll('.section-drawing .force').length === count;
  await page.until('two wheels more stand in the section', drawn, wheels + 2);
  await page.press('Undo (Ctrl Z): Add several wheels');
  await page.until('and are taken back together', drawn, wheels);

  // The surfaces have their names in the section and between the layers.
  await page.press('Substructure layers');
  await page.sees('Subgrade surface', '.section-drawing');
  await page.sees('Subgrade surface', '.form');
  await page.picture('layers');
  // A limit is set in a window of its own, and one that lacks its value is not taken.
  await page.press('Add a limit');
  await page.press('Use');
  await page.sees('This is still needed.', 'dialog');
  await page.press('Cancel');
  await page.press('Rail, sleeper and ballast');
  await page.run(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true, cancelable: true })));
  check(await page.run(() => document.activeElement.getAttribute('role') === 'combobox'), 'the keys lead to the field for commands');
  await page.sees('New', '.finder');
  await page.run(() => document.activeElement.blur());

  // The key Tab enters the commands once, and the arrows move in them.
  const ribbon = await page.run(() => {
    const buttons = [...document.querySelectorAll('.ribbon button')];
    const stops = () => buttons.flatMap(({ tabIndex }, i) => (tabIndex === 0 ? [i] : [])).join();
    const before = stops();
    buttons[0].focus();
    buttons[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }));
    return [before, stops(), String(buttons.indexOf(document.activeElement))];
  });
  check(ribbon.join(' ') === '0 1 1', 'the commands are one stop for the key Tab');

  // Esc in the field for commands empties it, and then leads back.
  const escape = await page.run(() => {
    const from = document.activeElement;
    const key = (target, more) => target.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...more }));
    key(document, { key: 'k', ctrlKey: true });
    const field = document.activeElement;
    field.value = 'speed';
    key(field, { key: 'Escape' });
    const first = field.value === '' && document.activeElement === field;
    key(field, { key: 'Escape' });
    return first && document.activeElement === from;
  });
  check(escape, 'Esc leaves the field for commands in two steps');
  const found = await page.run(() => {
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true, cancelable: true }));
    const field = document.activeElement;
    field.value = 'speed';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    return document.activeElement.matches('.form input');
  });
  check(found, 'and it leads to a field of the calculation');
  // The number in that field is selected, and with selected text the menu for copying is allowed.
  await page.run(() => document.activeElement.blur());

  // The web view must not load the page anew and drop the work.
  const kept = await page.run(() => {
    const always = { bubbles: true, cancelable: true };
    const events = [
      new KeyboardEvent('keydown', { ...always, key: 'F5' }),
      new KeyboardEvent('keydown', { ...always, key: 'r', ctrlKey: true }),
      new MouseEvent('contextmenu', always),
    ];
    return events.every((event) => !document.body.dispatchEvent(event));
  });
  check(kept, 'the page cannot be loaded anew');

  // What has failed stays above the work with a way to go on, until it is solved.
  answer(join(folder, 'no such folder', 'copy'));
  await page.press('Save as…');
  await page.sees('The file cannot be written.', '.message.error');
  await page.sees('Your changes are still open here.', '.message.error');
  await page.picture('failed');

  // Saving keeps the id; a copy gets its own.
  await page.press('Save');
  await page.sees('Saved in line.coypud.', '.status');
  check(await page.run(() => document.querySelector('.message') === null), 'the message goes when the file is saved');
  check(read(calculation).id === id, 'the id has stayed');
  check(read(calculation).items[0].track.rail.second_moment.value === 3038.3, 'the file holds the change');
  answer(join(folder, 'copy'));
  await page.press('Save as…');
  await page.sees('Saved in copy.coypud as a separate calculation');
  const copy = read(join(folder, 'copy.coypud'));
  check(copy.id !== id && /^[0-9a-f-]{36}$/.test(copy.id), 'the copy has an id of its own');

  // Whoever presses Enter without reading removes nothing.
  await page.press('Remove…');
  check(await page.run(() => document.activeElement.innerText === 'Keep'), 'the safe answer has the keyboard');
  await page.press('Keep');

  // The calculation sheet on the page and as a file.
  await page.press('Calculation sheet');
  await page.sees('All numbers came out the same to the last digit.');
  await page.picture('sheet');
  answer(`${folder}/`);
  await page.press('LaTeX…');
  await page.sees('Written: Example line.tex');
  const latex = readFileSync(join(folder, 'Example line.tex'), 'utf8');
  check(latex.includes('\\end{document}'), 'the LaTeX document is whole');

  // What goes to Builder names the calculation and its file.
  await page.press('Review');
  await page.sees('A limit is not kept', 'table.review');
  await page.sees('Superstructure', 'table.review');
  await page.sees('Substructure', 'table.review');
  await page.picture('review');
  answer(`${folder}/`);
  await page.press('Result…');
  await page.sees('Written: Example line.result.designer.json');
  const { calculation: reference } = read(join(folder, 'Example line.result.designer.json'));
  check(reference.id === copy.id && reference.file_name === 'copy.coypud', 'the result names its calculation');

  await page.press('Methods');
  await page.sees('Odemark');
  // Two methods share the identifier "given", each in its own calculation.
  for (const name of ['Dynamic factor given by the user', 'Neutral temperature given by the user']) {
    await page.press(name);
    await page.sees(name, '.method .panel-title');
  }
  // A result in the review leads to its place in the calculation.
  await page.press('Review');
  await page.sees('Vertical pressure under the ballast', 'table.review');
  await page.press('Vertical pressure under the ballast');
  await page.sees('Vertical pressure under the ballast', '.result.active');
  await page.press('Examples');
  await page.sees('28 of 28 examples give the known results');
  await page.picture('examples');

  // An example becomes a calculation of the user.
  await page.press('Open as a calculation');
  await page.sees('Not in a file yet');
  await page.sees('25.00 kN·m');

  // A user who changes their mind in the dialog loses nothing.
  answer('');
  await page.press('Save');
  await wait(300);
  await page.sees('Not in a file yet');

  // The colours and the language are remembered.
  const paper = () => page.run(() => getComputedStyle(document.body).backgroundColor);
  const start = await paper();
  await page.press('Appearance');
  await page.press('Light');
  const light = await paper();
  check(start === light, 'the program begins in the light colours');
  await page.press('Dark');
  const dark = await paper();
  check(light !== dark, 'the dark colours are others');
  const accent = () => page.run(() => getComputedStyle(document.documentElement).getPropertyValue('--accent'));
  const blue = await accent();
  await page.press('Teal');
  check((await accent()) !== blue, 'and so is another accent');
  await page.press('Čeština');
  await page.sees('Výsledky musí před použitím zkontrolovat kvalifikovaná osoba.');
  await page.press('Zavřít');
  await page.picture('czech');
  // The app is ended from outside here, and not closed as by a user. So the choices must be in its file first.
  await page.until('the settings are in their file', () => {
    window.__TAURI_INTERNALS__.invoke('start').then(({ settings }) => (window.inFile = settings));
    return window.inFile?.language === 'cs' && window.inFile.theme === 'dark' && window.inFile.accent === 'teal';
  });
  await page.close();
  page = await Page.open([]);
  await page.sees('Metody zvolte sami');
  await page.sees('Zatím není v souboru');
  check((await paper()) === dark, 'the page opens in the dark colours');
  check(!existsSync(join(folder, 'calculation.coypud')), 'nothing was written without a place');
}

if (windows && !process.env.CI) {
  console.error('On Windows this test would change the settings of the app on this computer. It is for the build server.');
  process.exit(1);
}
let failed = false;
try {
  await main();
  console.log('The app works.');
} catch (error) {
  failed = true;
  console.error(`FAILED: ${error.stack}`);
  await page?.picture('failed').catch(() => {});
} finally {
  await page?.close();
  await remove(folder);
}
process.exit(failed ? 1 : 0);
