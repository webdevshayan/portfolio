import { Head, Link } from '@inertiajs/react';
import type { CSSProperties } from 'react';

import { SiteChrome } from '../../components/chrome';
import type { Post, SiteProps } from '../../types';

interface Props extends SiteProps {
    post: Post;
}

export default function BlogShow({ name, role, availability, links, post }: Props) {
    const site = { name, role, availability, links };

    return (
        <>
            <Head title={`${post.title}, Shayan Ali`} />

            <SiteChrome site={site}>
                <article className="wrap pt-[clamp(3rem,10vh,6rem)] pb-[clamp(3rem,10vh,6rem)]">
                    <Link
                        href="/blog"
                        className="mono text-[13px] text-[var(--muted)] hover:text-[var(--accent)]"
                        data-reveal="true"
                    >
                        Back to all posts
                    </Link>

                    <div
                        className="mono mt-6 flex flex-wrap items-baseline gap-x-5 gap-y-1 text-[12px] text-[var(--muted)]"
                        data-reveal="true"
                    >
                        <span>{post.date}</span>
                        <span>{post.tags.join(' / ')}</span>
                    </div>

                    <h1
                        className="title mt-3 max-w-[24ch] text-[clamp(1.8rem,4.5vw,3rem)]"
                        data-reveal="true"
                        style={{ '--i': 1 } as CSSProperties}
                    >
                        {post.title}
                    </h1>

                    {/* Server-rendered markdown from content/posts, composed
                        in the Rust handler with comrak. */}

                    <div
                        className="prose mt-10"
                        data-reveal="true"
                        style={{ '--i': 2 } as CSSProperties}
                        dangerouslySetInnerHTML={{ __html: post.html }}
                    />
                </article>
            </SiteChrome>
        </>
    );
}
