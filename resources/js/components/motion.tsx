import { useEffect, useRef, useState, type ReactNode } from 'react';

const reducedMotion = () =>
    typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/* Preloader: deterministic 0 to 100 count, once per session, click to skip,
   and never rendered for reduced-motion users. */

export function Preloader() {
    const [count, setCount] = useState(0);
    const [done, setDone] = useState(true);

    useEffect(() => {
        if (reducedMotion() || sessionStorage.getItem('preloader-seen')) {
            return;
        }
        setDone(false);
        const start = performance.now();
        const duration = 1050;
        let frame = 0;

        const tick = (now: number) => {
            const t = Math.min((now - start) / duration, 1);
            setCount(Math.round(t * 100));
            if (t < 1) {
                frame = requestAnimationFrame(tick);
            } else {
                sessionStorage.setItem('preloader-seen', '1');
                setDone(true);
            }
        };
        frame = requestAnimationFrame(tick);
        return () => cancelAnimationFrame(frame);
    }, []);

    if (done) {
        return null;
    }

    return (
        <div
            className={`preloader ${count >= 100 ? 'is-done' : ''}`}
            onClick={() => {
                sessionStorage.setItem('preloader-seen', '1');
                setDone(true);
            }}
            aria-hidden="true"
        >
            {count}
        </div>
    );
}

/* Cursor aura: a dot that tracks the pointer and a ring that lags behind.
   Fine pointers only, never for reduced-motion users. */

export function CursorAura() {
    const dot = useRef<HTMLDivElement>(null);
    const ring = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!window.matchMedia('(pointer: fine)').matches || reducedMotion()) {
            return;
        }
        const target = { x: window.innerWidth / 2, y: window.innerHeight / 2 };
        const pos = { ...target };
        let frame = 0;
        let hot = false;

        const onMove = (e: MouseEvent) => {
            target.x = e.clientX;
            target.y = e.clientY;
            const el = e.target as HTMLElement | null;
            const nextHot = !!el?.closest('a, button, [data-magnetic]');
            if (nextHot !== hot) {
                hot = nextHot;
                ring.current?.classList.toggle('is-hot', hot);
            }
        };

        const render = () => {
            pos.x += (target.x - pos.x) * 0.16;
            pos.y += (target.y - pos.y) * 0.16;
            if (dot.current) {
                dot.current.style.transform = `translate(${target.x}px, ${target.y}px) translate(-50%, -50%)`;
            }
            if (ring.current) {
                ring.current.style.transform = `translate(${pos.x}px, ${pos.y}px) translate(-50%, -50%)`;
            }
            frame = requestAnimationFrame(render);
        };

        window.addEventListener('mousemove', onMove);
        frame = requestAnimationFrame(render);
        return () => {
            window.removeEventListener('mousemove', onMove);
            cancelAnimationFrame(frame);
        };
    }, []);

    return (
        <>
            <div ref={ring} className="cursor-ring hidden md:block" aria-hidden="true" />
            <div ref={dot} className="cursor-dot hidden md:block" aria-hidden="true" />
        </>
    );
}

/* Scramble: text resolves character by character in a seeded, fixed order.
   Same text, same order, every run. No Math.random anywhere. */

function seededOrder(len: number, seed: number): number[] {
    const idx = Array.from({ length: len }, (_, i) => i);
    let s = seed >>> 0 || 1;
    const next = () => {
        s = (s * 1664525 + 1013904223) >>> 0;
        return s / 2 ** 32;
    };
    for (let i = len - 1; i > 0; i--) {
        const j = Math.floor(next() * (i + 1));
        [idx[i], idx[j]] = [idx[j], idx[i]];
    }
    return idx;
}

function hashSeed(text: string): number {
    let h = 2166136261;
    for (let i = 0; i < text.length; i++) {
        h ^= text.charCodeAt(i);
        h = Math.imul(h, 16777619);
    }
    return h >>> 0;
}

const GLYPHS = '/\\|<>_+=*';

export function Scramble({ text, className }: { text: string; className?: string }) {
    const [shown, setShown] = useState(text);

    useEffect(() => {
        if (reducedMotion()) {
            setShown(text);
            return;
        }
        const order = seededOrder(text.length, hashSeed(text));
        const revealed = new Set<number>();
        let ticks = 0;

        const timer = setInterval(() => {
            ticks++;
            for (let i = 0; i < 2 && order.length > 0; i++) {
                const at = order[(ticks - 1) * 2 + i];
                if (at !== undefined) {
                    revealed.add(at);
                }
            }
            let out = '';
            for (let i = 0; i < text.length; i++) {
                if (text[i] === ' ') {
                    out += ' ';
                } else if (revealed.has(i)) {
                    out += text[i];
                } else {
                    out += GLYPHS[ticks % GLYPHS.length];
                }
            }
            setShown(out);
            if (revealed.size >= text.length) {
                setShown(text);
                clearInterval(timer);
            }
        }, 28);

        return () => clearInterval(timer);
    }, [text]);

    return <span className={className}>{shown}</span>;
}

/* Magnetic: children drift toward the cursor while hovered. Fine pointers
   only, deterministic multiplier, transform only. */

export function Magnetic({ children }: { children: ReactNode }) {
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        const el = ref.current;
        if (!el || !window.matchMedia('(pointer: fine)').matches || reducedMotion()) {
            return;
        }
        const onMove = (e: MouseEvent) => {
            const rect = el.getBoundingClientRect();
            const dx = e.clientX - (rect.left + rect.width / 2);
            const dy = e.clientY - (rect.top + rect.height / 2);
            el.style.transform = `translate(${dx * 0.18}px, ${dy * 0.28}px)`;
        };
        const reset = () => {
            el.style.transform = '';
        };
        el.addEventListener('mousemove', onMove);
        el.addEventListener('mouseleave', reset);
        return () => {
            el.removeEventListener('mousemove', onMove);
            el.removeEventListener('mouseleave', reset);
        };
    }, []);

    return (
        <div ref={ref} data-magnetic className="inline-block will-change-transform">
            {children}
        </div>
    );
}

export { reducedMotion };
