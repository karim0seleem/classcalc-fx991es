'use client';
import { Suspense, lazy, useEffect, useRef, useState } from 'react';

const ClassCalc = lazy(() => import('./ClassCalc.jsx'));

/**
 * What the site imports. Nothing of the calculator is downloaded with the page:
 * it is fetched when its place comes near the visible part of the page.
 */
export default function Calculator(props) {
  const place = useRef(null);
  const [near, setNear] = useState(false);
  useEffect(() => {
    if (near) return undefined;
    const o = new IntersectionObserver((all) => { if (all.some((e) => e.isIntersecting)) setNear(true); }, { rootMargin: '200px' });
    o.observe(place.current);
    return () => o.disconnect();
  }, [near]);
  // the empty place has the size of the calculator, so the page does not jump
  const empty = (
    <div ref={place} className={props.className} aria-hidden="true"
      style={{ width: '100%', maxWidth: 'min(380px, calc(96vh * 630 / 1312))', aspectRatio: '630 / 1312', marginInline: 'auto', borderRadius: '14%/7%', background: '#2c2c2c', ...props.style }} />
  );
  return near ? <Suspense fallback={empty}><ClassCalc {...props} /></Suspense> : empty;
}
