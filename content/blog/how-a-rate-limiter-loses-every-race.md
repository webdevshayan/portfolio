---
title: "The Rate Limiter That Never Fired"
description: "Formless promises 10 submissions per minute per IP. A parallel burst got 35+ through with zero 429s, because the limiter read a count, checked it, and only then wrote. Here is the one-statement fix, the commit, and the tests that fail against the old code."
date: "2027-01-02"
tags: ["rate limiting", "race conditions", "serverless", "QA", "Shayan Ali"]
tags_line: "rate limiting · race conditions · serverless · QA"
prev_slug: "web-development-services-2026"
prev_title: "Web Development Services in 2026: What You Should Actually Get for Your Money"
---

[Formless](https://formless-xi.vercel.app) is a form embed: you paste one script tag into a static page, and submissions land in your Telegram behind a spam filter. The public submit endpoint promises a 10-per-minute-per-IP limit and a 50-per-day quota. Both were broken on day one, and the break was invisible unless you pushed hard enough: a parallel burst of 35+ submits in production produced zero 429s.

The limiter did what most limiters do. Read the count of recent hits for (form, ip). If it's under 10, allow. Write the new hit. Three steps, three round trips. Each submit takes about 1.7 seconds end to end, which is exactly the window a race needs: ten parallel requests all read the same count, all saw room, all wrote. The limit never fired because no single request ever saw a full window. I checked it locally with sequential curl calls, one after another, and it counted correctly every single time. Sequential testing cannot catch a race. That's on me.

The fix in `src/lib/ratelimit-db.ts` records the hit FIRST, in one statement:

```ts
const result = await getDb().run(sql`
  INSERT INTO rate_limit_hits (id, form_id, ip_hash, created_at)
  SELECT ${randomUUID()}, ${formId}, ${ipHashValue}, ${nowSeconds()}
  WHERE (
    SELECT count(*)
    FROM rate_limit_hits
    WHERE form_id = ${formId}
      AND ip_hash = ${ipHashValue}
      AND created_at > ${since}
  ) < ${limit}
`);
return Number(result.rowsAffected) > 0;
```

One INSERT ... SELECT with a WHERE that counts existing hits. In SQLite/libSQL a single statement runs under one write lock, so counting and writing are the same operation now. The 11th concurrent request re-counts inside its own statement, sees 10 committed hits, inserts nothing, and gets `rowsAffected = 0`, which the caller turns into a 429. Rejected requests consume no hit: their INSERT matches no rows.

Numbers, before and after, from the QA round that caught it ([PR #8](https://github.com/webdevshayan/formless/pull/8)). Before: 15 of 15 parallel submits accepted, zero 429s. After the fix ([commit 511d02c1](https://github.com/webdevshayan/formless/commit/511d02c1)), the same burst yields exactly 10 × 202 + 5 × 429. A burst landing at 45 of 50 daily quota admits exactly 5 more, and the counter lands on 50. Not 51. Not 49.

The part I care about most: two regression tests now fail against the old code and pass against the new one. The suite went from 105 to 115 tests, all green, `tsc` and `eslint` clean. A fix without a test that fails on the old code is a story, not a fix.

One honest limitation, documented in the code rather than hidden: the auth limiter is still in-memory and per-instance, which on serverless is a best-effort ceiling. The submit path had to be exact because it's the public, abusable one. If you want the full engineering case study, it lives in [webdevshayan/case-studies](https://github.com/webdevshayan/case-studies), and the app itself is at [formless-xi.vercel.app](https://formless-xi.vercel.app).
