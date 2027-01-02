// Steers the window of the real app. On Linux WebKitWebDriver does it, on Windows the debugging port of WebView2. Both
// speak over the local network of the computer alone.
import { spawn } from 'node:child_process';

const PORT = 4460;
const wait = (ms) => new Promise((done) => setTimeout(done, ms));

async function patiently(attempt, message) {
  let last;
  for (let i = 0; i < 300; i += 1) {
    try {
      const value = await attempt();
      if (value) return value;
    } catch (error) {
      last = error;
    }
    await wait(100);
  }
  throw new Error(`${message}: ${last?.message ?? 'no answer'}`);
}

/** A program that ends with this script, also when the script fails. */
function start(program, args, env, stdio) {
  const child = spawn(program, args, { env, stdio });
  process.once('exit', () => child.kill());
  return child;
}

/** The W3C WebDriver protocol. */
class Linux {
  static async open(app, args, env) {
    const window = new Linux();
    const automation = { TAURI_AUTOMATION: 'true', TAURI_WEBVIEW_AUTOMATION: 'true' };
    window.driver = start('WebKitWebDriver', [`--port=${PORT}`, '--host=127.0.0.1'], { ...env, ...automation }, 'ignore');
    await patiently(async () => (await window.send('GET', '/status')).ready, 'WebKitWebDriver');
    const options = { 'webkitgtk:browserOptions': { binary: app, args } };
    const { sessionId } = await window.send('POST', '/session', { capabilities: { alwaysMatch: options } });
    window.path = `/session/${sessionId}`;
    return window;
  }

  async send(method, path, body) {
    const response = await fetch(`http://127.0.0.1:${PORT}${path}`, {
      method,
      ...(body && { headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }),
    });
    const { value } = await response.json();
    if (!response.ok) throw new Error(`${value.error}: ${value.message}`);
    return value;
  }

  run(script, ...args) {
    return this.send('POST', `${this.path}/execute/sync`, { script: `return (${script}).apply(null, arguments)`, args });
  }

  async element(find, ...args) {
    const element = await this.run(find, ...args);
    // In a small window the driver takes an element for reachable that lies half behind the edge of its panel.
    if (element) await this.run((found) => found.scrollIntoView({ block: 'center' }), element);
    return element && `${this.path}/element/${Object.values(element)[0]}`;
  }

  async click(find, ...args) {
    const element = await this.element(find, ...args);
    if (element) await this.send('POST', `${element}/click`, {});
    return element !== null;
  }

  async write(find, name, text) {
    const element = await this.element(find, name);
    if (!element) return false;
    await this.send('POST', `${element}/clear`, {});
    await this.send('POST', `${element}/value`, { text });
    return true;
  }

  async picture() {
    return Buffer.from(await this.send('GET', `${this.path}/screenshot`), 'base64');
  }

  async close() {
    await this.send('DELETE', this.path).catch(() => {});
    const gone = new Promise((done) => this.driver.once('exit', done));
    this.driver.kill();
    await gone;
  }
}

const pages = async () => (await fetch(`http://127.0.0.1:${PORT}/json`)).json();

/** The Chrome DevTools protocol. The build server tells WebView2 to open the port, see `.github/workflows/ci.yml`. */
class Windows {
  static async open(app, args, env) {
    const window = new Windows();
    window.answers = new Map();
    window.app = start(app, args, env, 'inherit');
    const page = await patiently(async () => {
      if (window.app.exitCode !== null) throw new Error(`the app has ended with ${window.app.exitCode}`);
      return (await pages()).find(({ type, url }) => type === 'page' && !url.startsWith('about:'));
    }, 'the debugging port');
    window.socket = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((done, failed) => {
      window.socket.onopen = done;
      window.socket.onerror = () => failed(new Error('the debugging port refuses'));
    });
    window.socket.onmessage = ({ data }) => {
      const { id, result, error } = JSON.parse(data);
      const answer = window.answers.get(id);
      window.answers.delete(id);
      if (error) answer?.failed(new Error(error.message));
      else answer?.done(result);
    };
    return window;
  }

  send(method, params = {}) {
    const id = (this.last = (this.last ?? 0) + 1);
    return new Promise((done, failed) => {
      this.answers.set(id, { done, failed });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }

  async run(script, ...args) {
    const expression = `(${script}).apply(null, ${JSON.stringify(args)})`;
    const { result, exceptionDetails } = await this.send('Runtime.evaluate', { expression, returnByValue: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value ?? null;
  }

  /** Presses the mouse in the middle of the element. */
  async click(find, ...args) {
    const place = await this.run(`(...args) => {
      const element = (${find})(...args);
      if (!element) return null;
      element.scrollIntoView({ block: 'center' });
      const { x, y, width, height } = element.getBoundingClientRect();
      return { x: x + width / 2, y: y + height / 2 };
    }`, ...args);
    if (!place) return false;
    for (const type of ['mousePressed', 'mouseReleased']) {
      await this.send('Input.dispatchMouseEvent', { type, ...place, button: 'left', clickCount: 1 });
    }
    return true;
  }

  async write(find, name, text) {
    const found = await this.run(`(name) => {
      const element = (${find})(name);
      element?.focus();
      element?.select();
      return Boolean(element);
    }`, name);
    if (found) await this.send('Input.insertText', { text });
    return found;
  }

  async picture() {
    return Buffer.from((await this.send('Page.captureScreenshot')).data, 'base64');
  }

  async close() {
    const gone = new Promise((done) => this.app.once('exit', done));
    this.socket.close();
    this.app.kill();
    await gone;
    // The web view ends a moment after its app; until then the port shows the old page.
    await patiently(() => pages().then(() => false, () => true), 'the web view does not end');
  }
}

export const open = process.platform === 'win32' ? Windows.open : Linux.open;
