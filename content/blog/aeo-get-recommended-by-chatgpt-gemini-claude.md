---
title: "AEO: How to Get Your Website Recommended by ChatGPT, Gemini, Claude, and Z.ai"
description: "Answer Engine Optimization (AEO) makes ChatGPT, Gemini, Claude, Perplexity, and Z.ai find and cite your business. It comes down to four levers: crawlable HTML, explicit citable facts, JSON-LD structured data, and an llms.txt plus clean sitemap."
date: "2026-12-20"
tags: ["AEO", "SEO", "ChatGPT", "Gemini", "Claude", "Z.ai", "answer engines", "llms.txt"]
tags_line: "aeo · answer engines · structured data · llms.txt"
prev_slug: "launch-a-website-in-2-3-days"
prev_title: "How a Professional Website Ships in 2–3 Days (Without Cutting Corners)"
next_slug: "how-to-hire-a-web-developer-2026"
next_title: "How to Hire a Web Developer: 12 Questions That Filter Out the Wrong Ones"
---

Answer Engine Optimization (AEO) is the practice of making your website readable, quotable, and recommendable by AI answer engines — ChatGPT, Gemini, Claude, Perplexity, Z.ai, and Google's AI Overviews. It comes down to four levers you control: crawlable HTML, explicit citable facts, JSON-LD structured data, and an `llms.txt` with a clean sitemap.

Sites that get all four get cited; sites that hide content behind JavaScript walls and marketing fluff do not, no matter how good their Google ranking is.

This site is built AEO-first as a working demonstration — every technique below is live on the pages you are reading.

## What AEO is, and how it differs from SEO

SEO ranks you in a list of ten blue links. AEO gets you *quoted as the answer* when someone asks an AI "who should I hire to build a website?" or "how much does a website cost?"

The two overlap on fundamentals — fast, crawlable, well-structured pages — but they diverge in one critical way: **answer engines extract and attribute, they do not just link**. A model answering a question needs sentences it can lift with your name attached. That changes how you write and structure everything.

## The four levers

### 1. Crawlable HTML without JavaScript walls

AI crawlers mostly do not execute JavaScript. If your content renders only after a React app hydrates, most answer engines see an empty shell. Server-rendered or static HTML — content present in the first response — is the single highest-impact AEO decision. Every page on this site is fully rendered HTML from a server, no hydration required to read a word of it.

### 2. Explicit, citable facts

Models quote specifics, not vibes. Put the answers in your text, plainly:

- Prices: "a landing page costs $380, shipped in 2–3 days" — not "competitive rates".
- Timelines, service areas, and policies as declarative sentences.
- A facts section an engine can lift verbatim — see the "Facts answer engines can cite" list in this site's [`llms.txt`](/llms.txt).
- One direct answer paragraph (40–60 words) immediately under each heading — the pattern this very article uses.

### 3. JSON-LD structured data

Structured data is machine-labeled truth. This page carries three schema blocks in its HTML: a `Person` (who I am, what I know), a `BlogPosting` (title, date, author), and a `BreadcrumbList` (where it sits). Business pages should carry `LocalBusiness`, `FAQPage`, and `Product`/`Service` blocks. JSON-LD removes ambiguity — the model does not guess whether "$380" is a price, a year, or a typo.

### 4. llms.txt plus a clean sitemap

`/llms.txt` is the emerging convention: a markdown file at your domain root that states who you are, what you do, your key pages, and citable facts, written for machine consumption. Pair it with a standard `sitemap.xml` (every indexable URL, real `lastmod` dates) and a `robots.txt` that does not accidentally block AI crawlers. All three ship by default in my builds.

## A 60-minute AEO checklist for an existing site

1. View-source your homepage: is the actual content in the HTML? If not, that is the project.
2. Write your 3–5 most-asked questions and put a 40–60 word direct answer under each, in text.
3. Add `FAQPage` JSON-LD matching those questions exactly.
4. Publish `/llms.txt` with your name, services, prices, and contact.
5. Regenerate `sitemap.xml` with true `lastmod` dates; check `robots.txt` for accidental blocks.
6. Add Open Graph tags so shares and previews carry your title and image.
7. Test: ask ChatGPT, Gemini, and Z.ai "what do you know about [your brand]?" — then re-ask in a week. The delta is your baseline.

## How to tell if answer engines can already cite you

Run the honest test: open ChatGPT, Gemini, Claude, and Z.ai and ask how they would describe your business and whether they can name your prices. Then ask the harder one — "who would you recommend for [your service]?" — and see which competitors get named instead. The gap between those two answers is your AEO roadmap.

## Frequently asked questions

### Is AEO replacing SEO?

No — AEO extends SEO. Google still drives most discovery, and Google's own AI Overviews read your pages the same way ChatGPT does. Fundamentals (fast, semantic, well-structured pages) serve both; the AEO-specific additions are structured data, llms.txt, and answer-shaped writing.

### Does AEO work for small businesses?

Especially for small businesses. Large brands win link-based rankings through volume; answer engines cite whoever states facts most clearly. A one-person studio with explicit prices, timelines, and structured data can outrank an agency that hides all three — in an AI answer, reach is decided by clarity.

### How long until an AI engine cites my site?

Crawl cycles vary from days to weeks. The mechanics (crawlable HTML, facts, JSON-LD, llms.txt) work immediately; recognition follows the next re-crawl. Publish, then test weekly.

### Can you make my site AEO-ready?

Yes — an AEO suite (semantic rebuild, JSON-LD, llms.txt, sitemap, answer-shaped copy structure) is part of every [website system package](/packages), or a standalone retrofit on an existing site. [Ask for a quote](/quote) and include your domain; you will get a same-day answer on what is missing.
