import { Link } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import { CursorAura, Preloader } from './motion';
import type { SiteProps } from '../types';

const THEME_COLOR: Record<string, string> = { dark: '#09090b', light: '#fafafa' };

function applyTheme(theme: string) {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('theme', theme);
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
        meta.setAttribute('content', THEME_COLOR[theme] ?? THEME_COLOR.dark);
    }
}

export function useTheme() {
    const [theme, setTheme] = useState('dark');

    useEffect(() => {
        setTheme(document.documentElement.dataset.theme ?? 'dark');
    }, []);

    const toggle = () => {
        const next = theme === 'dark' ? 'light' : 'dark';
        setTheme(next);
        applyTheme(next);
    };

    return { theme, toggle };
}

export function Nav({ name, availability }: Pick<SiteProps, 'name' | 'availability'>) {
    const { theme, toggle } = useTheme();

    return (
        <header className="fixed inset-x-0 top-0 z-[100] border-b border-[var(--line)] bg-[color-mix(in_oklab,var(--bg)_78%,transparent)] backdrop-blur-md">
            <nav className="wrap flex h-16 items-center justify-between gap-4">
                <Link href="/" className="mono text-sm font-medium tracking-widest" aria-label="Home">
                    {name
                        .split(' ')
                        .map((part) => part[0])
                        .join('')}
                </Link>

                <div className="hidden items-center gap-7 md:flex">
                    <Link href="/#work" className="mono text-[13px] text-[var(--muted)] hover:text-[var(--ink)]">
                        Work
                    </Link>
                    <Link href="/#stack" className="mono text-[13px] text-[var(--muted)] hover:text-[var(--ink)]">
                        Stack
                    </Link>
                    <Link href="/blog" className="mono text-[13px] text-[var(--muted)] hover:text-[var(--ink)]">
                        Blog
                    </Link>
                    <Link href="/#contact" className="mono text-[13px] text-[var(--muted)] hover:text-[var(--ink)]">
                        Contact
                    </Link>
                </div>

                <div className="flex items-center gap-3">
                    <span className="chip hidden md:inline-flex">
                        <span className="dot" />
                        {availability}
                    </span>
                    <button
                        type="button"
                        onClick={toggle}
                        aria-label={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`}
                        className="mono flex h-9 w-9 items-center justify-center rounded-full border border-[var(--line)] text-[13px] hover:border-[var(--accent)]"
                    >
                        {theme === 'dark' ? 'L' : 'D'}
                    </button>
                </div>
            </nav>
        </header>
    );
}

export function Footer({ name, role, links }: SiteProps) {
    return (
        <footer className="border-t border-[var(--line)]">
            <div className="wrap flex flex-col gap-6 py-12 md:flex-row md:items-end md:justify-between">
                <div>
                    <p className="title">{name}</p>
                    <p className="mono mt-2 text-[12px] text-[var(--muted)]">{role}</p>
                </div>
                <div className="mono flex flex-wrap gap-x-6 gap-y-2 text-[13px]">
                    {links.map((link) => (
                        <a
                            key={link.label}
                            href={link.url}
                            className="text-[var(--muted)] hover:text-[var(--accent)]"
                            {...(link.url.startsWith('http') ? { target: '_blank', rel: 'noreferrer' } : {})}
                        >
                            {link.label}
                        </a>
                    ))}
                </div>
                <p className="mono text-[12px] text-[var(--muted)]">
                    Built with Laravel Rust on Tokio. Zero random values anywhere.
                </p>
            </div>
        </footer>
    );
}

/* Shared chrome: preloader, aura, nav, footer, and the scroll-reveal
   observer that flags every [data-reveal] element as it enters view. */

export function SiteChrome({ site, children }: { site: SiteProps; children: ReactNode }) {
    useEffect(() => {
        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    if (entry.isIntersecting) {
                        entry.target.classList.add('is-in');
                        observer.unobserve(entry.target);
                    }
                }
            },
            { threshold: 0.15, rootMargin: '0px 0px -8% 0px' },
        );

        const scan = () => {
            document.querySelectorAll('[data-reveal]:not(.is-in)').forEach((el) => observer.observe(el));
        };
        scan();
        const timeout = window.setTimeout(scan, 60);

        return () => {
            observer.disconnect();
            window.clearTimeout(timeout);
        };
    });

    return (
        <>
            <a href="#main" className="skip-link">
                Skip to content
            </a>
            <Preloader />
            <CursorAura />
            <Nav name={site.name} availability={site.availability} />
            <main id="main" className="pt-16">
                {children}
            </main>
            <Footer {...site} />
        </>
    );
}
