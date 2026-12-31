// The calculator without React: loads the engine (classcalc.wasm, made from web/src/lib.rs) and draws its display.

/** Key numbers of the engine, in the order of KEYS in core/src/keys.rs */
export const IDS = ('shift alpha mode on up down left right calc integral inv logk frac sqrt square powk log10 ln neg dms hyp sin cos tan '
  + 'rcl eng lparen rparen sd mplus 7 8 9 del ac 4 5 6 times divide 1 2 3 plus minus 0 dot exp ans eq').split(' ');
const W = 192, H = 63;
const STORE = 'classcalc-es';

let compiled; // one download and one compilation, however many calculators there are
function compile() {
  compiled ??= (async () => {
    const url = new URL('./classcalc.wasm', import.meta.url);
    const answer = await fetch(url);
    if (!answer.ok) throw new Error(`classcalc.wasm: ${answer.status}`);
    // a server that does not know the type of .wasm files still works, a little slower
    return /^application\/wasm/.test(answer.headers.get('content-type') ?? '')
      ? WebAssembly.compileStreaming(answer)
      : WebAssembly.compile(await answer.arrayBuffer());
  })().catch((e) => { compiled = undefined; throw e; });
  return compiled;
}

export async function createCalculator() {
  const module = await compile();
  let x, at, saved = '';

  function start() {
    x = new WebAssembly.Instance(module).exports;
    at = x.buffer();
    const r = crypto.getRandomValues(new Uint32Array(2));
    x.seed(r[0], r[1]);
    try {
      saved = localStorage.getItem(STORE) ?? '';
    } catch { /* no storage: the calculator starts with the usual settings */ }
    if (saved && saved.length < 200) {
      new Uint8Array(x.memory.buffer, at).set(new TextEncoder().encode(saved));
      x.load(saved.length);
    }
  }
  function save() {
    const n = x.save();
    const now = new TextDecoder().decode(new Uint8Array(x.memory.buffer, at, n));
    if (now === saved) return;
    saved = now;
    try { localStorage.setItem(STORE, now); } catch { /* as above */ }
  }
  start();

  return {
    press(id) {
      const k = IDS.indexOf(id);
      if (k < 0) return;
      try {
        x.press(k);
        save();
      } catch (e) {
        // an engine that failed cannot go on: begin again rather than stay dead
        console.error('ClassCalc', e);
        start();
      }
    },
    /** Dots (0 empty, 1 cursor, 2 full, 3 full without the cursor), bits of the signs, contrast 1 to 9 */
    look() {
      x.draw();
      return { dots: new Uint8Array(x.memory.buffer, at, W * H).slice(), signs: x.signs(), contrast: x.contrast() };
    },
  };
}

/** Paint the dots on a canvas, `zoom` pixels each */
export function paint(canvas, { dots, contrast }, zoom, blink) {
  const w = W * zoom;
  if (canvas.width !== w) {
    canvas.width = w;
    canvas.height = H * zoom;
  }
  const g = canvas.getContext('2d');
  g.clearRect(0, 0, w, H * zoom);
  g.fillStyle = `rgba(12,12,12,${Math.min(0.55 + 0.15 * contrast, 1)})`;
  const on = (v) => v === 2 || v === (blink ? 1 : 3);
  for (let y = 0; y < H; y++) {
    for (let c = 0; c < W; c++) {
      const from = c;
      while (c < W && on(dots[y * W + c])) c++;
      if (c > from) g.fillRect(from * zoom, y * zoom, (c - from) * zoom, zoom);
    }
  }
}

/** Keys of the computer keyboard: what is pressed on the calculator, or undefined */
export function fromKeyboard(key) {
  const digit = '٠١٢٣٤٥٦٧٨٩'.indexOf(key);
  const id = digit >= 0 && key.length === 1 ? String(digit) : MAP[key];
  return id?.split(' ');
}
const MAP = {
  Enter: 'eq', '=': 'eq', Backspace: 'del', Delete: 'del', Escape: 'ac', ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right',
  F1: 'shift', F2: 'alpha', F3: 'mode', '+': 'plus', '-': 'minus', '*': 'times', '/': 'divide', '.': 'dot', '(': 'lparen', ')': 'rparen', '^': 'powk',
  s: 'sin', c: 'cos', t: 'tan', l: 'ln', r: 'sqrt', f: 'frac', g: 'log10', '%': 'shift lparen', x: 'alpha rparen', p: 'shift exp', '!': 'shift inv', ',': 'shift rparen',
  ...Object.fromEntries([...'0123456789'].map((d) => [d, d])),
};
