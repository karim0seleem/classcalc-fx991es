'use client';
import { useEffect, useRef, useState } from 'react';
import { createCalculator, fromKeyboard, paint } from './engine.js';
import './ClassCalc.css';

const small = new URL('./case-small.webp', import.meta.url).href;
const large = new URL('./case.webp', import.meta.url).href;
const signs = new URL('./signs.webp', import.meta.url).href;

// The case is 773 × 1292 units; everything is placed in parts of that, so it follows any size
const W = 773, H = 1292;
const box = (x, y, w, h) => ({ left: `${x / W * 100}%`, top: `${y / H * 100}%`, width: `${w / W * 100}%`, height: `${h / H * 100}%` });
const KEYS = [
  ['shift', 67, 355, 80, 80],
  ['alpha', 164, 355, 80, 80],
  ['mode', 526.5, 355, 80, 80],
  ['on', 624, 355, 80, 80],
  ['up', 358, 352, 55, 74],
  ['down', 358, 454, 55, 74],
  ['left', 267.5, 412.75, 82, 54.5],
  ['right', 421.5, 412.75, 82, 54.5],
  ['calc', 67, 495, 91, 53.5],
  ['integral', 176.4, 495, 91, 53.5],
  ['inv', 504.6, 495, 91, 53.5],
  ['logk', 614, 495, 91, 53.5],
  ['frac', 67, 587, 91, 53.5],
  ['sqrt', 176.4, 587, 91, 53.5],
  ['square', 285.8, 587, 91, 53.5],
  ['powk', 395.2, 587, 91, 53.5],
  ['log10', 504.6, 587, 91, 53.5],
  ['ln', 614, 587, 91, 53.5],
  ['neg', 67, 679, 91, 53.5],
  ['dms', 176.4, 679, 91, 53.5],
  ['hyp', 285.8, 679, 91, 53.5],
  ['sin', 395.2, 679, 91, 53.5],
  ['cos', 504.6, 679, 91, 53.5],
  ['tan', 614, 679, 91, 53.5],
  ['rcl', 67, 771, 91, 53.5],
  ['eng', 176.4, 771, 91, 53.5],
  ['lparen', 285.8, 771, 91, 53.5],
  ['rparen', 395.2, 771, 91, 53.5],
  ['sd', 504.6, 771, 91, 53.5],
  ['mplus', 614, 771, 91, 53.5],
  ['7', 68, 869, 112, 76.5],
  ['8', 199, 869, 112, 76.5],
  ['9', 330.5, 869, 112, 76.5],
  ['del', 460, 869, 112, 76.5],
  ['ac', 591, 869, 112, 76.5],
  ['4', 68, 976.5, 112, 76.5],
  ['5', 199, 976.5, 112, 76.5],
  ['6', 330.5, 976.5, 112, 76.5],
  ['times', 460, 976.5, 112, 76.5],
  ['divide', 591, 976.5, 112, 76.5],
  ['1', 68, 1084, 112, 76.5],
  ['2', 199, 1084, 112, 76.5],
  ['3', 330.5, 1084, 112, 76.5],
  ['plus', 460, 1084, 112, 76.5],
  ['minus', 591, 1084, 112, 76.5],
  ['0', 68, 1191.5, 112, 76.5],
  ['dot', 199, 1191.5, 112, 76.5],
  ['exp', 330.5, 1191.5, 112, 76.5],
  ['ans', 460, 1191.5, 112, 76.5],
  ['eq', 591, 1191.5, 112, 76.5],
].map(([id, ...place]) => ({ id, style: box(...place) }));
const NAMES = {
  up: '▲', down: '▼', left: '◀', right: '▶', calc: 'CALC', integral: '∫', inv: 'x⁻¹', logk: 'log base', frac: 'fraction', sqrt: '√', square: 'x²', powk: 'x to the power', log10: 'log', neg: '(−)',
  dms: 'degrees', lparen: '(', rparen: ')', sd: 'S⇔D', mplus: 'M+', times: '×', divide: '÷', plus: '+', minus: '−', dot: '.', exp: '×10ˣ', ans: 'Ans', eq: '=',
};
const shape = (id) => (/^(shift|alpha|mode|on|up|down|left|right)$/.test(id) ? id.replace(/shift|alpha|mode|on/, 'round') : 'key');

// Signs above the dots. The picture has them in two rows, every other one in each, so that none touches its neighbour
const ROW = { x: 88, y: 79, w: 596, h: 25 };
const SIGNS = [64.5, 74.5, 84.8, 101.5, 118.3, 140.8, 166, 190.4, 208.8, 225, 235, 245, 258.8, 272.8, 295.8, 313.8, 322.6, 337.8].map((x) => 97.5 + (x - 60) * 1.977);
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
const DOTS = box(97.5, 108.7, 573, 188);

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
      paint(canvas.current, look, Math.max(1, Math.ceil(width / 192)), blink);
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
      <img src={large} srcSet={`${small} 480w, ${large} 850w`} sizes="(max-width: 480px) 100vw, 480px" width={W} height={H} alt="" draggable={false} decoding="async" />
      {SIGN_STYLES.map((s, i) => (shown >>> i & 1 ? <i key={i} style={s} /> : null))}
      <canvas ref={canvas} style={DOTS} width={192} height={63} aria-hidden="true" />
      {failed && <p style={DOTS} role="alert">Could not load. Refresh the page.</p>}
      {KEYS.map(({ id, style: s }) => (
        <button key={id} type="button" tabIndex={-1} data-key={id} data-down={down === id || undefined} className={shape(id)} style={s} aria-label={NAMES[id] ?? id.toUpperCase()} />
      ))}
    </div>
  );
}
