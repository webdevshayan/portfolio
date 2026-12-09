import { Head, Link } from '@inertiajs/react';
import type { CSSProperties } from 'react';

import { SiteChrome } from '../components/chrome';
import { Magnetic, Scramble } from '../components/motion';
import type { PostSummary, Project, SiteProps, Stat } from '../types';

interface Props extends SiteProps {
    stats: Stat[];
    projects: Project[];
    posts: PostSummary[];
}

const STACK = [
    'Rust',
    'Tokio',
    'Axum',
    'Laravel Rust',
    'TypeScript',
    'React',
    'Inertia',
    'Go',
    'Next.js',
    'Tailwind',
    'PostgreSQL',
    'SQLite',
    'bun',
    'GitHub Actions',
];

export default function Home({ name, role, availability, links, stats, projects, posts }: Props) {
    const site = { name, role, availability, links };

    return (
        <>
            <Head title="Shayan Ali, full-stack engineer and agent fleet manager" />

            <SiteChrome site={site}>
                {/* Hero */}

                <section className="wrap flex flex-col gap-7 pt-[clamp(4rem,14vh,8rem)] pb-[clamp(3rem,10vh,6rem)]">
                    <span className="kicker" data-reveal="true">
                        {role}
                    </span>
                    <h1 className="display" data-reveal="true" style={{ '--i': 1 } as CSSProperties}>
                        <Scramble text={name} />
                    </h1>
                    <p className="lead" data-reveal="true" style={{ '--i': 2 } as CSSProperties}>
                        I build AI-native products and run a six-agent fleet that ships them: reviews, verdicts, lessons
                        files, measured numbers. This site is a Laravel Rust app with zero runtime magic and a compiler
                        checking every query.
                    </p>
                    <div
                        className="flex flex-wrap items-center gap-4"
                        data-reveal="true"
                        style={{ '--i': 3 } as CSSProperties}
                    >
                        <Magnetic>
                            <Link href="/#work" className="btn btn-primary">
                                View work
                            </Link>
                        </Magnetic>
                        <Magnetic>
                            <Link href="/blog" className="btn">
                                Read the blog
                            </Link>
                        </Magnetic>
                    </div>
                </section>

                {/* Measured stats */}

                <section className="wrap grid grid-cols-2 gap-4 pb-[clamp(3rem,10vh,6rem)] md:grid-cols-4">
                    {stats.map((stat, i) => (
                        <div key={stat.label} className="card" data-reveal="true" style={{ '--i': i } as CSSProperties}>
                            <p className="display text-[clamp(2rem,4vw,3rem)]">{stat.value}</p>
                            <p className="mono mt-1 text-[12px] text-[var(--muted)]">{stat.label}</p>
                        </div>
                    ))}
                    <p className="mono col-span-2 text-[11px] text-[var(--muted)] md:col-span-4" data-reveal="true">
                        Measured from the public repos and the fleet registry on 2026-12-09.
                    </p>
                </section>

                {/* Stack marquee */}

                <section id="stack" className="marquee" aria-label="Technologies I work with">
                    <div className="marquee-track">
                        {[...STACK, ...STACK].map((item, i) => (
                            <span key={`${item}-${i}`}>{item}</span>
                        ))}
                    </div>
                </section>

                {/* Work */}

                <section id="work" className="section">
                    <div className="wrap">
                        <p className="kicker" data-reveal="true">
                            Selected work
                        </p>
                        <h2 className="title mt-3" data-reveal="true">
                            Shipped, measured, public
                        </h2>
                        <div className="mt-10 grid gap-4 md:grid-cols-2">
                            {projects.map((project, i) => (
                                <a
                                    key={project.name}
                                    href={project.url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="card block"
                                    data-reveal="true"
                                    style={{ '--i': i % 2 } as CSSProperties}
                                >
                                    <div className="flex items-baseline justify-between gap-3">
                                        <h3 className="mono text-[15px] font-medium">{project.name}</h3>
                                        <span className="mono text-[12px] text-[var(--muted)]" aria-hidden="true">
                                            {'->'}
                                        </span>
                                    </div>
                                    <p className="mt-3 text-[14px] text-[var(--muted)]">{project.description}</p>
                                    <div className="mt-4 flex flex-wrap gap-2">
                                        {project.tags.map((tag) => (
                                            <span key={tag} className="tag">
                                                {tag}
                                            </span>
                                        ))}
                                    </div>
                                </a>
                            ))}
                        </div>
                    </div>
                </section>

                {/* Latest posts */}

                <section className="section">
                    <div className="wrap">
                        <p className="kicker" data-reveal="true">
                            Writing
                        </p>
                        <h2 className="title mt-3" data-reveal="true">
                            Latest posts
                        </h2>
                        <div className="mt-8 flex flex-col">
                            {posts.map((post, i) => (
                                <Link
                                    key={post.slug}
                                    href={`/blog/${post.slug}`}
                                    className="group flex flex-col gap-1 border-t border-[var(--line)] py-5 md:flex-row md:items-baseline md:gap-6"
                                    data-reveal="true"
                                    style={{ '--i': i } as CSSProperties}
                                >
                                    <span className="mono text-[12px] text-[var(--muted)]">{post.date}</span>
                                    <span className="text-[15px] font-medium group-hover:text-[var(--accent)]">
                                        {post.title}
                                    </span>
                                    <span className="text-[13px] text-[var(--muted)] md:ml-auto">
                                        {post.description.slice(0, 68)}
                                    </span>
                                </Link>
                            ))}
                        </div>
                        <div className="mt-6" data-reveal="true">
                            <Magnetic>
                                <Link href="/blog" className="btn">
                                    All posts
                                </Link>
                            </Magnetic>
                        </div>
                    </div>
                </section>

                {/* Contact */}

                <section id="contact" className="section">
                    <div className="wrap flex flex-col gap-5 pb-[clamp(3rem,10vh,6rem)]">
                        <p className="kicker" data-reveal="true">
                            Contact
                        </p>
                        <h2 className="title" data-reveal="true">
                            Have something ambitious?
                        </h2>
                        <a
                            href="mailto:webdevshayan@gmail.com"
                            className="display text-[clamp(1.6rem,5vw,3.4rem)] hover:text-[var(--accent)]"
                            data-reveal="true"
                        >
                            webdevshayan@gmail.com
                        </a>
                    </div>
                </section>
            </SiteChrome>
        </>
    );
}
