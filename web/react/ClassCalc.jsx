'use client';
import { useEffect, useRef, useState } from 'react';
import { createCalculator, fromKeyboard, paint } from './engine.js';
import './ClassCalc.css';

const small = new URL('./case-small.webp', import.meta.url).href;
const large = new URL('./case.webp', import.meta.url).href;
const signs = new URL('./signs.webp', import.meta.url).href;

// The case is 630 × 1312 units; everything is placed in parts of that, so it follows any size
const W = 630, H = 1312;
const box = (x, y, w, h) => ({ left: `${x / W * 100}%`, top: `${y / H * 100}%`, width: `${w / W * 100}%`, height: `${h / H * 100}%` });
const KEYS = [
  ['shift', 69.3, 486.4, 50, 50],
  ['alpha', 151.2, 486.4, 50, 50],
  ['mode', 427, 486.4, 50, 50],
  ['on', 509, 486.4, 50, 50],
  ['up', 291.7, 480.1, 45.2, 60.6],
  ['down', 291.7, 563.3, 45.2, 60.6],
  ['left', 218.1, 529.7, 67, 44.6],
  ['right', 343.5, 529.7, 67, 44.6],
  ['calc', 61.5, 592.5, 70.8, 43.2],
  ['integral', 148.5, 592.5, 70.8, 43.2],
  ['inv', 410.1, 592.5, 70.8, 43.2],
  ['logk', 497.2, 592.5, 70.8, 43.2],
  ['frac', 61.5, 667.4, 70.8, 43.2],
  ['sqrt', 148.5, 667.4, 70.8, 43.2],
  ['square', 235.4, 667.4, 70.8, 43.2],
  ['powk', 322.8, 667.4, 70.8, 43.2],
  ['log10', 410.1, 667.4, 70.8, 43.2],
  ['ln', 497.2, 667.4, 70.8, 43.2],
  ['neg', 61.5, 742.7, 70.8, 43.2],
  ['dms', 148.5, 742.7, 70.8, 43.2],
  ['hyp', 235.4, 742.7, 70.8, 43.2],
  ['sin', 322.8, 742.7, 70.8, 43.2],
  ['cos', 410.1, 742.7, 70.8, 43.2],
  ['tan', 497.2, 742.7, 70.8, 43.2],
  ['rcl', 61.5, 817.5, 70.8, 43.2],
  ['eng', 148.5, 817.5, 70.8, 43.2],
  ['lparen', 235.4, 817.5, 70.8, 43.2],
  ['rparen', 322.8, 817.5, 70.8, 43.2],
  ['sd', 410.1, 817.5, 70.8, 43.2],
  ['mplus', 497.2, 817.5, 70.8, 43.2],
  ['7', 61.8, 904.8, 86.4, 62],
  ['8', 167.2, 904.8, 86.4, 62],
  ['9', 272, 904.8, 86.4, 62],
  ['del', 377, 904.8, 86.4, 62],
  ['ac', 481.8, 904.8, 86.4, 62],
  ['4', 61.8, 995.6, 86.4, 62],
  ['5', 167.2, 995.6, 86.4, 62],
  ['6', 272, 995.6, 86.4, 62],
  ['times', 377, 995.6, 86.4, 62],
  ['divide', 481.8, 995.6, 86.4, 62],
  ['1', 61.8, 1086.8, 86.4, 62],
  ['2', 167.2, 1086.8, 86.4, 62],
  ['3', 272, 1086.8, 86.4, 62],
  ['plus', 377, 1086.8, 86.4, 62],
  ['minus', 481.8, 1086.8, 86.4, 62],
  ['0', 61.8, 1177.6, 86.4, 62],
  ['dot', 167.2, 1177.6, 86.4, 62],
  ['exp', 272, 1177.6, 86.4, 62],
  ['ans', 377, 1177.6, 86.4, 62],
  ['eq', 481.8, 1177.6, 86.4, 62],
].map(([id, ...place]) => ({ id, style: box(...place) }));
const NAMES = {
  up: '▲', down: '▼', left: '◀', right: '▶', calc: 'CALC', integral: '∫', inv: 'x⁻¹', logk: 'log base', frac: 'fraction', sqrt: '√', square: 'x²', powk: 'x to the power', log10: 'log', neg: '(−)',
  dms: 'degrees', lparen: '(', rparen: ')', sd: 'S⇔D', mplus: 'M+', times: '×', divide: '÷', plus: '+', minus: '−', dot: '.', exp: '×10ˣ', ans: 'Ans', eq: '=',
};
const shape = (id) => (/^(shift|alpha|mode|on|up|down|left|right)$/.test(id) ? id.replace(/shift|alpha|mode|on/, 'round') : 'key');

// Signs above the dots. The picture has them in two rows, every other one in each, so that none touches its neighbour
const ROW = { x: 82, y: 218, w: 498, h: 24 };
const SIGNS = [64.5, 74.5, 84.8, 101.5, 118.3, 140.8, 166, 190.4, 208.8, 225, 235, 245, 258.8, 272.8, 295.8, 313.8, 322.6, 337.8].map((x) => 88 + (x - 60) * 1.59);
const SIGN_STYLES = SIGNS.map((x, i) => {
  const from = Math.max(ROW.x, i > 1 ? (SIGNS[i - 2] + x) / 2 : 0);
  const to = Math.min(ROW.x + ROW.w, i < 16 ? (SIGNS[i + 2] + x) / 2 : 1e9);
  const w = to - from;
  return {
    ...box(from, ROW.y, w, ROW.h),
    backgroundImage: `url("${signs}")`,
    backgroundSize: `${ROW.w / w * 100}% 200%`,
    backgroundPosition: `${(from - ROW.x) / (ROW.w - w) * 100}% ${i % 2 * 100}%`,
  };
});
const DOTS = box(88, 242, 460.8, 148.8);

/** The calculator. It takes the width it is given; keys of the keyboard work after a click on it. */
export default function ClassCalc({ className = '', style, autoFocus = false }) {
  const root = useRef(null);
  const canvas = useRef(null);
  const machine = useRef(null);
  const [shown, setShown] = useState(0);
  const [failed, setFailed] = useState(false);
  const [down, setDown] = useState(null);
  const pressed = useRef(false);

  useEffect(() => {
    let over = false;
    let calc, look, timer, blink = true, waiting = [];
    const draw = () => {
      if (!look || !canvas.current) return;
      const width = canvas.current.clientWidth * (window.devicePixelRatio || 1);
      paint(canvas.current, look, Math.max(1, Math.ceil(width / 96)), blink);
    };
    const refresh = () => {
      look = calc.look();
      blink = true;
      clearInterval(timer);
      // a timer only while there is a cursor to blink
      if (look.dots.some((d) => d & 1)) timer = setInterval(() => { if (!document.hidden) { blink = !blink; draw(); } }, 500);
      draw();
      setShown(look.signs);
    };
    machine.current = (ids) => {
      if (!calc) { waiting.push(...ids); return; }
      ids.forEach(calc.press);
      refresh();
    };
    createCalculator().then((c) => {
      if (over) return;
      calc = c;
      waiting.forEach(calc.press);
      waiting = [];
      refresh();
    }).catch((e) => { console.error('ClassCalc', e); if (!over) setFailed(true); });
    const sizes = new ResizeObserver(draw);
    sizes.observe(canvas.current);
    if (autoFocus) root.current.focus({ preventScroll: true });
    return () => { over = true; clearInterval(timer); sizes.disconnect(); };
  }, [autoFocus]);

  const flash = useRef(0);
  useEffect(() => () => clearTimeout(flash.current), []);
  const onKeyDown = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const ids = fromKeyboard(e.key);
    if (!ids) return;
    e.preventDefault();
    e.stopPropagation();
    machine.current(ids);
    setDown(ids.at(-1));
    clearTimeout(flash.current);
    flash.current = setTimeout(() => setDown(null), 120);
  };
  // a key works at the moment it is touched, like a real one
  const onPointerDown = (e) => {
    const id = e.target.dataset?.key;
    if (!id || e.button !== 0) return;
    e.preventDefault();
    root.current.focus({ preventScroll: true });
    pressed.current = true;
    machine.current([id]);
    clearTimeout(flash.current);
    setDown(id);
  };
  // screen readers click without touching
  const onClick = (e) => {
    const id = e.target.dataset?.key;
    if (id && !pressed.current) machine.current([id]);
    pressed.current = false;
  };
  const up = () => setDown(null);

  return (
    <div ref={root} className={`classcalc ${className}`} style={style} dir="ltr" tabIndex={0} role="group" aria-label="Scientific calculator"
      onKeyDown={onKeyDown} onPointerDown={onPointerDown} onPointerUp={up} onPointerCancel={up} onPointerLeave={up} onClick={onClick}>
      <img src={large} srcSet={`${small} 416w, ${large} 691w`} sizes="(max-width: 400px) 100vw, 380px" width={W} height={H} alt="" draggable={false} decoding="async" />
      {SIGN_STYLES.map((s, i) => (shown >>> i & 1 ? <i key={i} style={s} /> : null))}
      <canvas ref={canvas} style={DOTS} width={96} height={31} aria-hidden="true" />
      {failed && <p style={DOTS} role="alert">Could not load. Refresh the page.</p>}
      {KEYS.map(({ id, style: s }) => (
        <button key={id} type="button" tabIndex={-1} data-key={id} data-down={down === id || undefined} className={shape(id)} style={s} aria-label={NAMES[id] ?? id.toUpperCase()} />
      ))}
    </div>
  );
}
