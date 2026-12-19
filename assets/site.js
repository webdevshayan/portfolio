/* site.js — portfolio behaviours. Motion runs only for visitors who allow it;
   headless browsers and reduced-motion users get the finished page at rest. */
(function () {
  'use strict';

  var doc = document;
  var reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // Motion gate: hidden/entrance states exist only under html.m-live.
  if (!reduce) doc.documentElement.classList.add('m-live');
  var live = doc.documentElement.classList.contains('m-live');

  // -- vh guard (iOS toolbar resize) -------------------------------------
  function vh() {
    doc.documentElement.style.setProperty('--vh100', window.innerHeight + 'px');
  }
  vh();
  window.addEventListener('resize', vh, { passive: true });

  // -- hero entrance: picture/window first, then words, in reading order --
  var enter = [].slice.call(doc.querySelectorAll('.m-enter'));
  if (live && enter.length) {
    enter.forEach(function (el, i) {
      if (!el.style.getPropertyValue('--d')) el.style.setProperty('--d', (i * 60) + 'ms');
    });
    requestAnimationFrame(function () {
      requestAnimationFrame(function () {
        enter.forEach(function (el) { el.classList.add('m-in'); });
      });
    });
  } else {
    enter.forEach(function (el) { el.classList.add('m-in'); });
  }

  // -- quiet reveals: content visible by default; a below-fold block is
  //    hidden only once its observer is armed, and never for headings,
  //    media, articles, focused or targeted elements (the kit contract) ----
  var reveals = [].slice.call(doc.querySelectorAll('[data-reveal]'));
  if (live && reveals.length && 'IntersectionObserver' in window) {
    reveals.forEach(function (block) {
      if (block.dataset.mRvDone) return;
      block.dataset.mRvDone = '1';
      if (block.closest('.hero, [data-still]') ||
          block.matches('h1,h2,h3,img,picture,video,figure,li,article,.tile,.btn-row')) return;
      var box = block.getBoundingClientRect();
      if (box.top < window.innerHeight * 3) return;
      if (!box.height || box.height / 3 > window.innerHeight || block.matches(':target,:focus-within')) return;
      var io;
      var show = function () {
        io.disconnect();
        block.classList.remove('m-wait');
        block.removeEventListener('focusin', show);
      };
      io = new IntersectionObserver(function (entries) {
        if (entries.some(function (e) { return e.isIntersecting && e.intersectionRatio >= 1 / 3; })) show();
      }, { threshold: 1 / 3 });
      block.classList.add('m-wait');
      block.addEventListener('focusin', show);
      io.observe(block);
    });
  }

  // -- mobile menu --------------------------------------------------------
  var toggle = doc.getElementById('menuToggle');
  var menu = doc.getElementById('mobileMenu');
  if (toggle && menu) {
    toggle.addEventListener('click', function () {
      var open = menu.hasAttribute('hidden');
      if (open) { menu.removeAttribute('hidden'); } else { menu.setAttribute('hidden', ''); }
      toggle.setAttribute('aria-expanded', String(open));
    });
    menu.addEventListener('click', function (e) {
      if (e.target.closest('a')) {
        menu.setAttribute('hidden', '');
        toggle.setAttribute('aria-expanded', 'false');
      }
    });
  }

  // -- seam: the visitor tries the fix ------------------------------------
  var seam = doc.querySelector('[data-seam]');
  if (seam) {
    var range = seam.querySelector('input[type="range"]');
    var after = seam.querySelector('[data-seam-after]');
    if (range && after) {
      var apply = function () {
        after.style.clipPath = 'inset(0 0 0 ' + range.value + '%)';
        seam.style.setProperty('--p', range.value + '%');
      };
      range.addEventListener('input', apply);
      apply();
    }
  }

  // -- copy email ---------------------------------------------------------
  var copy = doc.getElementById('copyEmail');
  var note = doc.getElementById('copyNote');
  if (copy) {
    copy.addEventListener('click', function () {
      var done = function () {
        if (!note) return;
        note.textContent = 'Copied to clipboard';
        window.setTimeout(function () { note.textContent = ''; }, 2200);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText('webdevshayan@gmail.com').then(done, done);
      } else {
        var t = doc.createElement('input');
        t.value = 'webdevshayan@gmail.com';
        doc.body.appendChild(t);
        t.select();
        try { doc.execCommand('copy'); } catch (e) { /* noop */ }
        doc.body.removeChild(t);
        done();
      }
    });
  }

  // -- one screen shows one email action: nav button steps aside ----------
  var twin = doc.querySelector('[data-twin-src]');
  var navBtn = doc.querySelector('.nav-site .btn[data-twin]');
  if (twin && navBtn && 'IntersectionObserver' in window) {
    new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        navBtn.setAttribute('data-twin', e.isIntersecting ? 'off' : 'on');
      });
    }, { threshold: 0.25 }).observe(twin);
  }

  // -- the headline is said once: the nav brand name steps aside while the
  //    hero's h1 is on screen (the avatar stays) --------------------------
  var heroName = doc.querySelector('#top h1');
  var brandName = doc.querySelector('[data-brand-name]');
  if (heroName && brandName && 'IntersectionObserver' in window) {
    new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        brandName.setAttribute('data-twin', e.isIntersecting ? 'off' : 'on');
      });
    }, { threshold: 0.15 }).observe(heroName);
  }

  // -- the one scroll moment: the seam window drifts 96px slower ----------
  var para = doc.querySelector('[data-scroll="parallax"]');
  if (para && live) {
    var depth = 96, ticking = false;
    var drift = function () {
      ticking = false;
      var r = para.getBoundingClientRect();
      var vh = window.innerHeight || 1;
      // progress -1..1 as the block crosses the screen; the window trails 96px
      var p = 1 - 2 * Math.min(1, Math.max(0, (r.top + r.height / 2) / (vh + r.height)));
      var win = para.querySelector('.seam__window');
      if (win) win.style.transform = 'translateY(' + (depth * p / 2).toFixed(1) + 'px)';
    };
    var onScroll = function () {
      if (!ticking) { ticking = true; requestAnimationFrame(drift); }
    };
    window.addEventListener('scroll', onScroll, { passive: true });
    drift();
  }
})();
