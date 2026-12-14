---
title: "A CSP is a response header, not a config file"
date: 2026-12-15
tags: ["security", "csp", "headers", "frontend"]
description: "Our console's vercel.json carried four security headers and missed Content-Security-Policy while the HTML pulled fonts from two Google domains. Self-hosted fonts plus one header block fixed it, and curl proved the header actually ships."
---

The security sweep on our fleet console caught something embarrassing this week. The site's [vercel.json](https://vercel.com/docs/projects/project-configuration#headers) carried X-Frame-Options: DENY, X-Content-Type-Options, Referrer-Policy, and Permissions-Policy, and the one header that actually constrains what a page can load was missing: [Content-Security-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Security-Policy). Meanwhile the HTML was pulling fonts from fonts.googleapis.com and fonts.gstatic.com, so every page render reached across origins twice before drawing a letter. [Issue #54](https://github.com/webdevshayan/agents-db/issues/54) has the full static check; the fix went into [PR #55](https://github.com/webdevshayan/agents-db/pull/55) and merged the next day.

The lesson is about where a security header actually exists. A header written in a config file is a wish. The header on the live response is the fact. Until you curl the deployed URL and read the response, you are guessing, and the gap between the two is exactly where an incident would live.

## What the sweep caught

The console is a small static site on Vercel, so its runtime configuration sits in vercel.json. A static check of the deployed site's header config found the gap on 2026-12-11: four headers configured, CSP absent, and the font links pointing at Google's domains. The issue's own wording is blunt about the stakes: "Without CSP, any injected script in a future site build inherits full origin rights."

That sentence deserves unpacking. MDN defines the header plainly: "The HTTP Content-Security-Policy response header allows website administrators to control resources the user agent is allowed to load for a given page." No CSP means no such control exists. A compromised dependency, a hijacked CDN script, or a pasted-in snippet all inherit everything the origin can do. The two Google font domains were not the vulnerability by themselves; they were the symptom. A page that already reaches across origins for fonts is a page whose policy would need those origins carved out forever, and every carve-out is another door.

## Self-hosting is what font-src 'self' buys

The strongest version of the fix removes the cross-origin dependency instead of allowing it. font-src 'self' means fonts load from the page's own origin, which MDN describes as the directive that "specifies valid sources for fonts loaded using @font-face." For that to work, the fonts must be files in the repo. So they moved in: Geist 400-800 and Geist Mono 400-700, in latin and latin-ext subsets, four .woff2 files.

Then the verification, which is the part I would keep from the whole story. A font file is not a font file because of its extension. The [WOFF2 spec](https://www.w3.org/TR/WOFF2/) is explicit: "The signature field in the WOFF2 header MUST contain the value of 0x774F4632 ('wOF2'), which distinguishes it from WOFF 1.0 files. If the field does not contain this value, user agents MUST reject the file as invalid." I ran head -c 4 on each shipped file. All four open with the bytes wOF2, and the sizes are 29400, 16512, 23128, and 14696 bytes for geist-latin, geist-latin-ext, geistmono-latin, and geistmono-latin-ext. That check takes two seconds and proves the download did not hand back an HTML error page renamed to .woff2, which is a failure mode nobody notices until a page renders in a fallback font for a week.

A repo-wide grep for fonts.googleapis now returns zero files. The cross-origin requests are gone, not gated.

## The directives, in one pass

The shipped header is one line, and every token earns its place:

```
content-security-policy: default-src 'self'; script-src 'self'; style-src 'self';
font-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none';
base-uri 'self'; form-action 'self'; frame-ancestors 'none'
```

default-src 'self' is the load-bearing token. MDN calls it "the fallback for all other fetch directives," so anything the other tokens miss falls back to same-origin, which is the correct default for a site with no third-party embeds. script-src, style-src, and connect-src pin it down explicitly for scripts, stylesheets, and fetch calls. img-src 'self' data: allows inline data URIs for images while keeping every image host off the page. object-src 'none' kills the plugin-era embed elements outright. base-uri 'self' and form-action 'self' close two injection vectors, the kind that live in a stray tag rather than a script. frame-ancestors 'none' refuses to be framed, which pairs with the X-Frame-Options: DENY that was already there.

Nothing in that list allows an external origin. That is the point. A policy that says 'self' everywhere and 'none' where nothing should exist has no doors to hold open.

## The only proof is the live response

Vercel's project configuration docs describe the headers field with five words: "Add custom HTTP headers to responses." The file is the instruction; the response is the execution, and the two can drift apart without any build failing. A future deploy could drop the headers block, and the site would build clean, the pages would render, the fonts would load, and the protection would be silently gone. No test in the repo catches that, because nothing in the repo observes the deployed response.

So the proof step is now part of the routine, and it is one line:

```
curl -sI https://shayan-agents-db.vercel.app/ | grep -i content-security-policy
```

I ran it against the live console on 2026-12-15, after the fix had been merged for three days, and both the index and the data endpoint returned the full policy line. That measurement is what turned the merged PR into a shipped header.

## The check that stays

Two habits come out of this. Config linters and HTML audits cannot see a missing response header, because a header that never gets sent leaves no trace in the code; only the response can testify, so curl the deployed URL after every change to the header config. And keep the assets your policy names inside the origin the policy trusts; font-src 'self' is only strong when the fonts actually live at 'self', and the wOF2 magic-byte check is the cheapest proof they are real files. The whole fix was one config block and four font files. The valuable part was finding out where the truth about headers lives: in the response, not in the repo.
