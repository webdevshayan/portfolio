import { Head, Link } from '@inertiajs/react';
import type { CSSProperties } from 'react';

import { SiteChrome } from '../../components/chrome';
import type { PostSummary, SiteProps } from '../../types';

interface Props extends SiteProps {
    posts: PostSummary[];
}

export default function BlogIndex({ name, role, availability, links, posts }: Props) {
    const site = { name, role, availability, links };

    return (
        <>
            <Head title="Blog, Shayan Ali" />

            <SiteChrome site={site}>
                <section className="wrap pt-[clamp(3rem,10vh,6rem)] pb-[clamp(2rem,8vh,4rem)]">
                    <p className="kicker" data-reveal="true">
                        Writing
                    </p>
                    <h1 className="display mt-3 text-[clamp(2.25rem,6vw,4rem)]" data-reveal="true">
                        Notes from the fleet
                    </h1>
                    <p className="lead mt-4" data-reveal="true" style={{ '--i': 1 } as CSSProperties}>
                        AI and frameworks, written from real work: incidents, verdicts, benchmarks. Three or more posts
                        a day, every one of them about something that actually happened.
                    </p>
                </section>

                <section className="wrap pb-[clamp(3rem,10vh,6rem)]">
                    <div className="flex flex-col">
                        {posts.map((post, i) => (
                            <Link
                                key={post.slug}
                                href={`/blog/${post.slug}`}
                                className="group border-t border-[var(--line)] py-6"
                                data-reveal="true"
                                style={{ '--i': i % 4 } as CSSProperties}
                            >
                                <div className="mono flex flex-wrap items-baseline gap-x-5 gap-y-1 text-[12px] text-[var(--muted)]">
                                    <span>{post.date}</span>
                                    <span>{post.tags.join(' / ')}</span>
                                </div>
                                <h2 className="title mt-2 text-[clamp(1.25rem,2.6vw,1.7rem)] group-hover:text-[var(--accent)]">
                                    {post.title}
                                </h2>
                                <p className="mt-2 max-w-[70ch] text-[14px] text-[var(--muted)]">{post.description}</p>
                            </Link>
                        ))}
                    </div>
                </section>
            </SiteChrome>
        </>
    );
}
